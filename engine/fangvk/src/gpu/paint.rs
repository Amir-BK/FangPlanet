// fangvk::gpu::paint - meshes drawn with a program's own shaders (compute.rs painter_create; fangvk/README.md, "Meshes with your own shaders").
// The push constants are the view-projection matrix with the reversed depth, as distant things have it, and OWN_FLOATS of the program's.

use fang::math::Vec3;

use super::{vk, Gpu, GroveDraw, MeshId, BOUND_FAR, FRAME_PUSH_BYTES};
use crate::compute::{barrier, BufferId, DrawerId};
use crate::mesh::{Vertex, GROVE_INSTANCE_BYTES, VERTEX_BYTES};
use crate::sys::*;

pub const OWN_FLOATS: usize = 16;

impl Gpu {
    // Draws an uploaded mesh (upload_mesh or upload_shape). The first three of `own` are the mesh's offset, as draw_mesh has it: the shader has to add
    // it. False if the mesh is outside the view, or there is no such painter.
    pub fn paint_mesh(&mut self, painter: DrawerId, id: MeshId, own: &[f32; OWN_FLOATS]) -> bool {
        if !self.in_frame || self.look.on || id >= self.meshes.len() || !self.meshes[id].live {
            return false;
        }
        let m = &self.meshes[id];
        let (buffer, offset, vertices, indices, index_at) = (m.buffer, m.offset, m.vertices, m.indices, m.index_at);
        let (center, radius) = (m.center + Vec3::new(own[0], own[1], own[2]), m.radius);
        if vertices == 0 && indices == 0 {
            return false;
        }
        if !self.visible(center, radius) {
            self.stats.culled += 1;
            return false;
        }
        if !self.paint_bind(painter, own) {
            return false;
        }
        let bufs: [u64; 1] = [buffer];
        let offs: [u64; 1] = [offset];
        // SAFETY: recording inside the render pass with the painter's pipeline bound; the range holds the mesh's vertices, and upload_shape checked
        // that every index names one of them
        unsafe {
            vkCmdBindVertexBuffers(self.cmd, 0, 1, bufs.as_ptr(), offs.as_ptr());
            if indices > 0 {
                vkCmdBindIndexBuffer(self.cmd, buffer, index_at, INDEX_TYPE_UINT32);
                vkCmdDrawIndexed(self.cmd, indices, 1, 0, 0, 0);
            } else {
                vkCmdDraw(self.cmd, vertices, 1, 0, 0);
            }
        }
        self.stats.draws += 1;
        self.stats.triangles += indices.max(vertices) / 3;
        true
    }

    // Draws one list of trees (gpu/grove.rs: grove_reserve, grove_load, the shapes) with a painter made for them. It needs no richer look. `time` is not
    // used: the wind's clock is the program's own. False if nothing was drawn.
    pub fn paint_grove(&mut self, painter: DrawerId, d: &GroveDraw, own: &[f32; OWN_FLOATS]) -> bool {
        let fits = self.in_frame && !self.look.on && d.count > 0 && d.verts > 0 && d.shape < self.meshes.len() && self.meshes[d.shape].live && d.verts <= self.meshes[d.shape].indices && (d.first + d.count) as usize <= self.grove.used;
        if !fits || !self.paint_bind(painter, own) {
            return false;
        }
        let slot = self.frame_slot;
        let bufs: [u64; 2] = [self.meshes[d.shape].buffer, self.grove.buf[slot]];
        let offs: [u64; 2] = [self.meshes[d.shape].offset, (d.first as usize * GROVE_INSTANCE_BYTES) as u64];
        // SAFETY: recording inside the render pass with the painter's pipeline bound; the shape has at least `verts` indices, which all name one of its
        // vertices in binding 0 (upload_shape), and binding 1 holds `count` records from `first` on (`fits`)
        unsafe {
            vkCmdBindVertexBuffers(self.cmd, 0, 2, bufs.as_ptr(), offs.as_ptr());
            vkCmdBindIndexBuffer(self.cmd, bufs[0], self.meshes[d.shape].index_at, INDEX_TYPE_UINT32);
            vkCmdDrawIndexed(self.cmd, d.verts, d.count, 0, 0, 0);
        }
        self.stats.draws += 1;
        self.stats.triangles += (d.verts / 3) * d.count;
        true
    }

    // Draws corners that exist for this frame only. False if they did not fit (the buffer grows for the next frame).
    pub fn paint_now(&mut self, painter: DrawerId, verts: &[Vertex], own: &[f32; OWN_FLOATS]) -> bool {
        if !self.in_frame || self.look.on || verts.is_empty() {
            return false;
        }
        let bytes = verts.len() * VERTEX_BYTES;
        if !self.dyn_ensure_room(bytes) || !self.paint_bind(painter, own) {
            return false;
        }
        let bufs: [u64; 1] = [self.dyn_buf];
        let offs: [u64; 1] = [self.dyn_cursor as u64];
        // SAFETY: dyn_ensure_room made room for `bytes` bytes at dyn_cursor; recording inside the render pass with the painter's pipeline bound
        unsafe {
            std::ptr::copy_nonoverlapping(verts.as_ptr() as *const u8, self.dyn_ptr.add(self.dyn_cursor), bytes);
            vkCmdBindVertexBuffers(self.cmd, 0, 1, bufs.as_ptr(), offs.as_ptr());
            vkCmdDraw(self.cmd, verts.len() as u32, 1, 0, 0);
        }
        self.dyn_cursor += (bytes + 15) & !15usize;
        self.stats.draws += 1;
        self.stats.triangles += (verts.len() / 3) as u32;
        true
    }

    // The numbers that all painters may read in this frame (compute.rs painters_read, binding 0). After begin_frame, before the first paint_ call.
    pub fn painters_frame(&mut self, words: &[f32]) {
        if self.in_frame {
            let slot = self.frame_slot;
            self.compute.frame_block(slot, words);
        }
    }

    // A storage buffer with this content, for painters_read. Between frames only, and not often: it waits for the GPU.
    pub fn storage_from(&mut self, words: &[u32]) -> Result<BufferId, String> {
        if self.in_frame || words.is_empty() {
            return Err("storage_from: inside a frame, or nothing to store".to_string());
        }
        let bytes = words.len() * 4;
        let id = self.compute.storage_create(bytes as u64)?;
        let to = self.compute.buffer(id).map(|b| b.0).unwrap_or(0);
        // (queued mesh copies use the staging buffer)
        self.settle()?;
        self.flush_uploads()?;
        self.ensure_staging(bytes)?;
        let cur = self.staging_cur;
        // SAFETY: the staging buffer is mapped whole, holds at least `bytes` bytes, and no copy is queued; `words` has `bytes` bytes
        unsafe { std::ptr::copy_nonoverlapping(words.as_ptr() as *const u8, self.staging_ptr[cur], bytes) };
        let xfer = self.xfer_cmd[self.frame_slot];
        let begin = VkCommandBufferBeginInfo { s_type: STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO, p_next: std::ptr::null(), flags: COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT, p_inheritance_info: std::ptr::null() };
        // SAFETY: the transfer command buffer is idle (settle() waited for all frames and every use waits for xfer_fence)
        vk("vkBeginCommandBuffer", unsafe { vkBeginCommandBuffer(xfer, &begin) })?;
        let region = VkBufferCopy { src_offset: 0, dst_offset: 0, size: bytes as u64 };
        // SAFETY: recording; the region is inside both buffers, which have the transfer usages
        unsafe { vkCmdCopyBuffer(xfer, self.staging_buf[cur], to, 1, &region) };
        barrier(xfer, PIPELINE_STAGE_TRANSFER_BIT, PIPELINE_STAGE_VERTEX_SHADER_BIT | PIPELINE_STAGE_FRAGMENT_SHADER_BIT, ACCESS_TRANSFER_WRITE_BIT, ACCESS_SHADER_READ_BIT);
        // SAFETY: the command buffer is recording
        vk("vkEndCommandBuffer", unsafe { vkEndCommandBuffer(xfer) })?;
        let cmds: [VkCommandBuffer; 1] = [xfer];
        let submit = VkSubmitInfo { s_type: STRUCTURE_TYPE_SUBMIT_INFO, p_next: std::ptr::null(), wait_semaphore_count: 0, p_wait_semaphores: std::ptr::null(), p_wait_dst_stage_mask: std::ptr::null(), command_buffer_count: 1, p_command_buffers: cmds.as_ptr(), signal_semaphore_count: 0, p_signal_semaphores: std::ptr::null() };
        // SAFETY: the submit info points at live locals; the fence is unsignaled
        vk("vkQueueSubmit", unsafe { vkQueueSubmit(self.queue, 1, &submit, self.xfer_fence) })?;
        self.wait_fence(self.xfer_fence)?;
        Ok(id)
    }

    // Binds the painter's pipeline and gives it its constants.
    fn paint_bind(&mut self, painter: DrawerId, own: &[f32; OWN_FLOATS]) -> bool {
        let pipe = self.compute.drawer_pipeline(painter);
        if pipe == 0 {
            return false;
        }
        let mut pc = [0.0f32; 32];
        for i in 0..16 {
            pc[i] = self.tree_vp[i];
            pc[16 + i] = own[i];
        }
        let shared = self.compute.painters_set(self.frame_slot);
        let layout = match shared {
            Some((layout, _)) => layout,
            None => self.layout,
        };
        // SAFETY: recording inside the render pass; the pipeline was made for it with `layout`, which is the scenery's or has the same push constants
        // and the painters' set; pc is FRAME_PUSH_BYTES long
        unsafe {
            vkCmdBindPipeline(self.cmd, PIPELINE_BIND_POINT_GRAPHICS, pipe);
            if let Some((layout, set)) = shared {
                let sets: [u64; 1] = [set];
                vkCmdBindDescriptorSets(self.cmd, PIPELINE_BIND_POINT_GRAPHICS, layout, 0, 1, sets.as_ptr(), 0, std::ptr::null());
            }
            vkCmdPushConstants(self.cmd, layout, SHADER_STAGE_VERTEX_BIT | SHADER_STAGE_FRAGMENT_BIT, 0, FRAME_PUSH_BYTES, pc.as_ptr() as *const u8);
        }
        // the next scenery draw binds its own pipeline and vertices again
        self.bound_pipe = BOUND_FAR;
        self.bound_vb_block = usize::MAX;
        true
    }
}
