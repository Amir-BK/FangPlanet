// fangvk::typing - what a key types, for a line of text such as a game's console (Window::take_typed). The keys are positional, as in the
// key mask: a key types what a US keyboard has there, whatever the layout of the system, so commands can be typed with any layout on.

pub const CONSOLE: char = '`'; // the key left of 1, and F1 (where another keyboard has something else there)
pub const ENTER: char = '\n';
pub const BACKSPACE: char = '\u{8}';
pub const REPORT: char = '\u{13}'; // F8: something is to be reported (worldvk's report.rs)
pub const UP: char = '\u{11}'; // the arrow keys
pub const DOWN: char = '\u{12}';
pub const TAB: char = '\t';

pub const MAX_TYPED: usize = 64; // what a window keeps between two calls of take_typed

// The keys of editing a line that the key mask has not, or mixes with letters (W A S D are its arrows): the bits of Window::edit_keys. S is here for
// Ctrl+S, since nothing is typed while Ctrl is down and the mask knows S as the arrow Down.
pub const EDIT_LEFT: u32 = 1;
pub const EDIT_RIGHT: u32 = 2;
pub const EDIT_UP: u32 = 4;
pub const EDIT_DOWN: u32 = 8;
pub const EDIT_HOME: u32 = 16;
pub const EDIT_END: u32 = 32;
pub const EDIT_DELETE: u32 = 64;
pub const EDIT_S: u32 = 128;

const DIGITS: &[u8; 12] = b"1234567890-=";
const TOP: &[u8; 12] = b"qwertyuiop[]";
const HOME: &[u8; 11] = b"asdfghjkl;'";
const LOW: &[u8; 10] = b"zxcvbnm,./";

// The character of the key at this PC scan code (set 1; an X keycode is it plus 8 in the main block), or None if it types nothing.
pub fn typed(scan: usize, shift: bool) -> Option<char> {
    let b = if scan >= 0x02 && scan <= 0x0D {
        DIGITS[scan - 0x02]
    } else if scan >= 0x10 && scan <= 0x1B {
        TOP[scan - 0x10]
    } else if scan >= 0x1E && scan <= 0x28 {
        HOME[scan - 0x1E]
    } else if scan >= 0x2C && scan <= 0x35 {
        LOW[scan - 0x2C]
    } else if scan == 0x39 {
        b' '
    } else if scan == 0x0E {
        return Some(BACKSPACE);
    } else if scan == 0x1C {
        return Some(ENTER);
    } else if scan == 0x0F {
        return Some(TAB);
    } else if scan == 0x29 || scan == 0x3B {
        return Some(CONSOLE);
    } else if scan == 0x42 {
        return Some(REPORT);
    } else {
        return None;
    };
    Some(if shift { shifted(b) } else { b } as char)
}

// What a key types with exact typing on (Window::set_exact_typing: for a text in which every letter counts, as a scene's): what a US keyboard has
// there, capitals with Shift and every sign. The console's key types what it does (but `~` with Shift); F8 and the rest too.
pub fn exact(scan: usize, shift: bool) -> Option<char> {
    if shift && scan == 0x29 {
        return Some('~');
    }
    let c = if scan == 0x2B { '\\' } else { typed(scan, false)? };
    if !shift {
        return Some(c);
    }
    if c >= 'a' && c <= 'z' {
        return Some(c.to_ascii_uppercase());
    }
    Some(match c {
        '1' => '!',
        '2' => '@',
        '3' => '#',
        '4' => '$',
        '5' => '%',
        '6' => '^',
        '7' => '&',
        '8' => '*',
        '9' => '(',
        '0' => ')',
        '-' => '_',
        '=' => '+',
        '[' => '{',
        ']' => '}',
        ';' => ':',
        '\'' => '"',
        ',' => '<',
        '.' => '>',
        '/' => '?',
        '\\' => '|',
        _ => c,
    })
}

// What Shift makes of a key: the signs of a US keyboard that fang's font has. Letters stay small, and the rest is as without it.
// (web/input.mjs has the same list.)
fn shifted(b: u8) -> u8 {
    match b {
        b';' => b':',
        b'-' => b'_',
        b'=' => b'+',
        b'/' => b'?',
        b',' => b'<',
        b'.' => b'>',
        b'1' => b'!',
        b'3' => b'#',
        b'5' => b'%',
        b'9' => b'(',
        b'0' => b')',
        _ => b,
    }
}
