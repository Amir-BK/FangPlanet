# Vela — planetary exploration craft

The design is built around a **single, continuous pressure hull, a panoramic flight deck and two sculpted engine shoulders**. It should feel like something an experienced explorer would save up to own, maintain carefully and happily spend several weeks living aboard.

The most important change from the original is the relationship between the parts. The wings grow out of the engine housings. The windshield follows the curvature of the bow. The interior follows the structure of the hull. The machinery is concentrated where it has a reason to exist.

## 1. Final concept images

I generated and reviewed several iterations, including corrections to the engine height, rear geometry, landing gear, cockpit seating and exterior composition. These are the five selected references.

### A. Front three-quarter

The defining features are the low visor, the floating white brow, the uninterrupted side glazing, the long orange taper and the deep graphite engine intakes. Preserve the enormous areas of quiet, uninterrupted white surface.

### B. Rear three-quarter, ramp deployed

The rear should feel like a sheltered entrance. The engine bells, rounded hatch surround, warm cargo vestibule and broad dark ramp make a particularly important composition because this is the view the player approaches on foot.

### C. Lounge looking forward

This is the interior design target. Pale oak, oatmeal upholstery, a gently vaulted headliner, very little exposed hardware, warm pools of light, and the landscape doing most of the decorating.

### D. Cockpit from behind the pilot

The pilot's chair is the central sculptural object of the interior. The dashboard wraps around it in a low, continuous arc, leaving the horizon unobstructed.

### E. Orthographic design sheet

**Modelling authority:** the images establish appearance, proportion and material character. The numerical specification below establishes geometry. In particular, image generation introduced some variation in the apparent distance between the hatch and exhausts, wing sweep, glazing length and furniture proportions. Use the specified coordinates wherever those disagree.

The landing mechanism below has been checked numerically for its required travel. A complete animated mesh and collision simulation have not been built or tested.

---

# 2. Master dimensions and construction conventions

All dimensions are in **metres**. All colour values are **sRGB hex**, converted to linear RGB before lighting.

| Property | Value |
|---|---:|
| Nose | z = −10.00 |
| Exhaust extremity | z = 8.95 |
| Overall length, closed | 18.95 |
| Overall length, ramp down on level ground | 19.60 |
| Maximum span | 15.60 |
| Maximum pressure hull width | 4.68 |
| Maximum height, level ground | 5.20 |
| Maximum cabin crown | 4.11 |
| Minimum central belly height | 0.70 |
| Finished deck | 1.15 |
| Nominal finished ceiling | 3.50 |
| Standing headroom | 2.35 |
| Engine centre spacing | 6.30 |
| Landing gear wheelbase equivalent | 9.70 |
| Main landing gear track | 5.50 |
| Target triangle count | 120,000–135,000 |

### Coordinate system

- Positive X is right when seated facing forward.
- Positive Y is upward.
- Positive Z is aft.
- The ship's plane of symmetry is X = 0.
- Ground height on the nominal landing surface is Y = 0.
- All coordinates are vehicle-local.

Use `s = −1` for the left side and `s = +1` for the right side. Mirrored parts use `x = s × abs(x)`.

### Primitive notation

The furniture and machinery schedules use the following conventions.

| Symbol | Geometry |
|---|---|
| B | Bevelled rectangular solid |
| L | Loft through specified sections |
| C | Cylinder or revolved profile |
| T | Swept tube or rail |
| P | Smooth surface patch |
| R | Rounded rectangular contour or extrusion |
| D | Recess cut into the parent surface |

`B(cx,cy,cz / width,height,depth / radius)` gives the centre, full dimensions and exterior bevel radius.

For cylindrical parts, dimensions are radius and axial length. Vertical cylinders use Y as their axis unless specified otherwise.

Do not implement the whole ship as a collection of intersecting closed solids. The hull, wing roots, nacelle shoulders and canopy should share trimmed boundaries or properly blended surfaces.

---

# 3. Primary pressure hull

## 3.1 Section equation

Build the hull as a longitudinal loft of asymmetric superellipses.

Each station defines:

- `w` — half-width.
- `b` — belly height.
- `m` — height of the widest point.
- `c` — crown height.
- `nu` — upper-half exponent.
- `nl` — lower-half exponent.

For a section parameter `θ` from 0 to 2π:

```text
a = cos(θ)
q = sin(θ)

n = q >= 0 ? nu : nl
h = q >= 0 ? c - m : m - b

x = w * sign(a) * abs(a)^(2/n)
y = m + h * sign(q) * abs(q)^(2/n)
z = stationZ
```

At a given height, the corresponding exterior half-width is:

```text
n = y >= m ? nu : nl
h = y >= m ? c - m : m - b

Xouter(y,z) = w * (1 - abs((y-m)/h)^n)^(1/n)
```

Use the latter function for mounting windows, panel curves, lighting recesses, trim and interior reveals.

### Interpolation

Use shape-preserving cubic Hermite interpolation along Z for all six section parameters.

- Prevent overshoot at maximum width and minimum belly height.
- Use chord-length-aware sampling around the section.
- Redistribute angular samples by approximate arc length.
- Calculate normals from surface derivatives.
- Share normals across continuous longitudinal patches.
- Keep separate normals at intentionally sharp material returns.

A linear loft between the listed rings will visibly damage the design.

## 3.2 Hull section table

| z | w | b | m | c | nu | nl |
|---:|---:|---:|---:|---:|---:|---:|
| −10.00 | 0.000 | 1.400 | 1.400 | 1.400 | 2.00 | 2.00 |
| −9.94 | 0.360 | 1.250 | 1.410 | 1.490 | 2.00 | 2.00 |
| −9.78 | 0.630 | 1.100 | 1.420 | 1.570 | 2.05 | 2.05 |
| −9.48 | 0.880 | 0.940 | 1.470 | 1.730 | 2.10 | 2.15 |
| −9.05 | 1.130 | 0.810 | 1.550 | 2.030 | 2.22 | 2.34 |
| −8.60 | 1.310 | 0.740 | 1.660 | 2.490 | 2.40 | 2.55 |
| −8.10 | 1.480 | 0.710 | 1.800 | 3.060 | 2.72 | 2.85 |
| −7.50 | 1.660 | 0.700 | 1.960 | 3.670 | 3.30 | 3.15 |
| −7.00 | 1.780 | 0.700 | 2.080 | 3.840 | 3.40 | 3.22 |
| −6.50 | 1.890 | 0.700 | 2.160 | 3.930 | 3.45 | 3.30 |
| −5.75 | 2.020 | 0.710 | 2.230 | 4.010 | 3.52 | 3.45 |
| −4.60 | 2.170 | 0.720 | 2.290 | 4.080 | 3.62 | 3.55 |
| −3.90 | 2.240 | 0.730 | 2.300 | 4.100 | 3.68 | 3.65 |
| −3.00 | 2.310 | 0.740 | 2.310 | 4.110 | 3.75 | 3.73 |
| −1.80 | 2.340 | 0.750 | 2.320 | 4.100 | 3.78 | 3.80 |
| 0.00 | 2.340 | 0.760 | 2.330 | 4.060 | 3.80 | 3.84 |
| 1.75 | 2.310 | 0.770 | 2.340 | 4.000 | 3.88 | 3.92 |
| 2.20 | 2.290 | 0.770 | 2.340 | 3.980 | 3.92 | 3.98 |
| 3.20 | 2.230 | 0.780 | 2.330 | 3.940 | 3.97 | 4.00 |
| 4.50 | 2.170 | 0.790 | 2.310 | 3.900 | 4.00 | 4.00 |
| 5.40 | 2.120 | 0.800 | 2.300 | 3.860 | 4.10 | 4.08 |
| 6.12 | 2.070 | 0.820 | 2.290 | 3.820 | 4.20 | 4.13 |
| 6.32 | 2.030 | 0.850 | 2.290 | 3.780 | 4.24 | 4.20 |
| 6.40 | 1.960 | 0.910 | 2.290 | 3.720 | 4.32 | 4.32 |

Close the first ring with a rounded pole. The final ring produces a rounded vertical transom containing the cargo opening.

The relatively high middle exponents provide headroom while preserving an aerodynamic exterior. Keep the roof continuously curved across its width, including the apparent flat region above the lounge.

### Primary surface finish

- Upper hull material M01.
- Lower hull material M02.
- Exterior skin thickness at visible returns 0.028–0.045.
- Full wall construction depth 0.12–0.42, varying with position.
- Transom perimeter return radius 0.085.
- Nose shell continuity through windshield surround.

## 3.3 Graphite belly

The graphite belly is a separate lower cladding surface following the parent loft.

Use the following boundary, mirrored on both sides.

| z | Boundary y |
|---:|---:|
| −9.94 | 1.38 |
| −9.55 | 1.21 |
| −8.80 | 1.085 |
| −7.50 | 1.095 |
| −5.75 | 1.165 |
| −3.00 | 1.235 |
| 0.00 | 1.295 |
| 2.20 | 1.320 |
| 4.50 | 1.285 |
| 6.40 | 1.245 |

Below this curve use M02. Set the cladding inward by 0.006 and insert an 0.008 dark seam where it meets the white finish.

The boundary should look like a continuous structural keel rising gently toward the stern.

---

# 4. Cockpit canopy and glazing

The canopy is the most important part of the exterior. It determines whether the craft looks deliberately designed.

The glass uses the hull's actual curvature. It replaces the outer shell within its aperture.

## 4.1 Main windshield

The windshield wraps over the bow and around both cockpit sides.

Construct each half between an outer/lower edge and an inner/upper edge. Mirror across the centreline, welding the glass on the centreline.

The X coordinates are obtained from `Xouter(y,z)`. Where the inner edge is on the crown, set X = 0 exactly.

| z | Lower edge y | Upper edge y | Upper edge location |
|---:|---:|---:|---|
| −9.48 | 1.730 | 1.730 | Crown |
| −9.30 | 1.685 | c(z) | Crown |
| −9.05 | 1.655 | 2.030 | Crown |
| −8.60 | 1.665 | 2.490 | Crown |
| −8.10 | 1.700 | 3.060 | Crown |
| −7.80 | 1.735 | c(z) | Crown |
| −7.55 | 1.755 | 3.540 | Brow begins |
| −7.00 | 1.795 | 3.500 | Brow |
| −6.50 | 1.835 | 3.475 | Brow |
| −5.75 | 1.880 | 3.455 | Brow |
| −4.60 | 1.940 | 3.440 | Brow |
| −3.90 | 1.980 | 3.435 | Rear return |

The upper edge should have a smooth transition from the crown into the side brow between z −7.80 and −7.40. Use a tangent-matched patch in this interval.

Close the rear edge with a swept curve passing through these `(z,y)` coordinates.

```text
(-3.90, 1.980)
(-3.78, 2.000)
(-3.65, 2.135)
(-3.28, 3.170)
(-3.26, 3.315)
(-3.36, 3.420)
(-3.53, 3.440)
```

Trim the upper and lower longitudinal boundaries into this curve.

### Glass and frame construction

| Layer | Dimensions | Material |
|---|---|---|
| Exterior glass | 0.018 nominal thickness, inset 0.012 | M08 |
| Black ceramic perimeter | 0.045 wide | M04 |
| Flexible seal | 0.012 wide, 0.006 exposed height | M05 |
| Structural frame | 0.070 wide, 0.065 deep | M03 |
| White exterior brow | 0.115 wide, 0.045 proud | M01 |
| Brow underside | 0.055 return | M04 |
| Interior reveal | 0.085–0.150 deep, R0.030 | M12 |

In the central forward region omit the longitudinal centre frame entirely.

A single narrow side mullion per side is permissible at z −5.10. It is 0.024 wide, finished M04, with approximately 0.010 exterior relief.

Use a consistent 0.042 radius around the smaller corners of the glass aperture and larger radii of 0.14–0.24 at the rear corner transitions.

### Cockpit visibility

Place the seated eye approximately at:

```text
(0, 2.38, -5.91)
```

The combination of low glass sill, low dashboard and shallow nose should allow approximately 10–12° of direct downward visibility over the centre of the nose, with more visibility to either side.

Do not place a thick centre console, high coaming or forward structural bar in this sightline.

## 4.2 Overhead cockpit skylight

A small dark roof light breaks up the large white brow.

Define a rounded, tapered patch on the upper hull.

| z | Half-width |
|---:|---:|
| −7.30 | 0.00 |
| −7.18 | 0.28 |
| −6.90 | 0.43 |
| −6.30 | 0.49 |
| −5.50 | 0.50 |
| −5.12 | 0.45 |
| −4.99 | 0.32 |
| −4.94 | 0.00 |

For each point:

```text
y = m + (c - m) * (1 - abs(x/w)^nu)^(1/nu)
```

- Glass inset 0.014.
- Perimeter frit 0.034.
- Interior opening width 0.88.
- Interior lining radius 0.045.
- Manual internal sliding sunshade concealed in the aft roof pocket.

The lounge roof remains solid.

## 4.3 Lounge windows

One continuous panoramic aperture on each side.

Construct the following rounded contour in the Z/Y plane and project it onto the exterior hull.

```text
(-2.94, 2.165)
(-2.89, 2.065)
(-2.72, 2.025)
(-1.70, 2.030)
( 0.00, 2.055)
( 1.40, 2.105)
( 1.61, 2.175)
( 1.71, 2.360)
( 1.735,2.940)
( 1.685,3.130)
( 1.530,3.235)
( 0.00, 3.285)
(-1.70, 3.310)
(-2.32, 3.300)
(-2.52, 3.235)
(-2.665,3.070)
(-2.92, 2.350)
```

Use a closed cubic curve with rounded corners. The front upper corner has a larger swept radius to match the cockpit pillar.

- Exterior glass M08.
- Exterior recess 0.016.
- Frit 0.035.
- Seal 0.010.
- Interior reveal M12.
- Inner sill radius 0.035.
- Optional internal structural joints at z −1.18 and 0.42, width 0.019.

The cabin glazing should look almost black in grazing reflections from outside while retaining a clear, gently warm view from inside.

---

# 5. Engine nacelles

The two engines are the second major external form. They should read as integrated machines with a definite intake, compression body, maintenance section, thermal section and exhaust.

## 5.1 Nacelle body

Engine centres:

```text
X = ±3.15
Nominal axis Y = 2.49
Z = 1.75 to 8.95
```

Use local coordinates `u = abs(x) − 3.15` and the same superellipse equation as the hull.

| z | w | b | m | c | nu | nl |
|---:|---:|---:|---:|---:|---:|---:|
| 1.750 | 0.795 | 1.695 | 2.490 | 3.285 | 2.00 | 2.00 |
| 1.795 | 0.870 | 1.605 | 2.490 | 3.375 | 2.00 | 2.00 |
| 1.900 | 0.945 | 1.490 | 2.490 | 3.495 | 2.05 | 2.05 |
| 2.100 | 0.982 | 1.390 | 2.495 | 3.605 | 2.12 | 2.10 |
| 2.400 | 1.000 | 1.305 | 2.500 | 3.705 | 2.20 | 2.20 |
| 2.850 | 1.000 | 1.245 | 2.510 | 3.760 | 2.30 | 2.33 |
| 3.400 | 0.995 | 1.225 | 2.520 | 3.790 | 2.40 | 2.43 |
| 4.000 | 0.992 | 1.245 | 2.525 | 3.785 | 2.46 | 2.44 |
| 4.750 | 0.988 | 1.290 | 2.520 | 3.755 | 2.44 | 2.40 |
| 5.500 | 0.985 | 1.345 | 2.510 | 3.700 | 2.36 | 2.32 |
| 6.200 | 0.980 | 1.395 | 2.500 | 3.645 | 2.28 | 2.25 |
| 6.850 | 0.973 | 1.440 | 2.485 | 3.570 | 2.20 | 2.18 |
| 7.350 | 0.960 | 1.490 | 2.475 | 3.485 | 2.12 | 2.10 |
| 7.850 | 0.935 | 1.530 | 2.465 | 3.415 | 2.06 | 2.06 |
| 8.250 | 0.910 | 1.555 | 2.460 | 3.365 | 2.00 | 2.00 |
| 8.500 | 0.895 | 1.565 | 2.460 | 3.355 | 2.00 | 2.00 |
| 8.650 | 0.875 | 1.585 | 2.460 | 3.335 | 2.00 | 2.00 |
| 8.950 | 0.815 | 1.645 | 2.460 | 3.275 | 2.00 | 2.00 |

From z 8.50 onwards the revolved exhaust components replace the corresponding surface of the loft.

The upper body is white. The lower quarter is graphite around the gear bay and fades into the white aft engine fairing by z 6.10.

## 5.2 Engine-to-hull shoulder

The pressure hull and nacelles overlap slightly near the intake. Replace their intersection with a compound fillet.

At each longitudinal station, form a smooth bridging patch between the outer upper hull and the upper inboard nacelle surface.

| z | Hull attachment \|x\| | Engine attachment \|x\| | Approx. upper blend y | Blend radius |
|---:|---:|---:|---:|---:|
| 1.85 | 2.22 | 2.46 | 3.12 | 0.08 |
| 2.25 | 2.12 | 2.58 | 3.40 | 0.17 |
| 2.85 | 1.98 | 2.70 | 3.57 | 0.25 |
| 3.80 | 1.90 | 2.77 | 3.64 | 0.32 |
| 4.80 | 1.90 | 2.74 | 3.58 | 0.30 |
| 5.60 | 1.96 | 2.62 | 3.47 | 0.22 |
| 6.15 | 2.00 | 2.52 | 3.28 | 0.14 |
| 6.40 | 1.96 | 2.38 | 3.08 | 0.07 |

Evaluate actual attachment heights on both parent surfaces. The listed Y values guide the crown of the transition.

Use cubic Hermite cross-curves with tangents from the parent surfaces. Match first derivatives at the joins.

Build a similar, smaller lower fillet.

- Lower blend begins z 2.10.
- Maximum lower fillet radius 0.18.
- Ends z 6.40.
- Keep all surfaces outside the cargo interior.
- Leave the gap between the two nacelles open aft of the transom.

A soft shadow valley where the nacelle meets the hull is desirable. An angular intersection line is not.

## 5.3 Intake assembly

Each intake is a revolved assembly around the local Z axis, centred at `(±3.15, 2.49)`.

The following is the radial profile from the outer skin around the lip into the intake.

| z | Radius | Material |
|---:|---:|---|
| 2.080 | 0.974 | M01 |
| 1.955 | 0.947 | M01 |
| 1.858 | 0.925 | M03 |
| 1.785 | 0.879 | M03 |
| 1.750 | 0.812 | M03 |
| 1.765 | 0.752 | M03 |
| 1.815 | 0.718 | M04 |
| 1.930 | 0.702 | M04 |
| 2.110 | 0.694 | M04 |
| 2.270 | 0.681 | M06 |
| 2.365 | 0.675 | M06 |

Use at least 48 radial segments.

The intake mouth should have a substantial rounded graphite lip with a genuinely deep cavity.

### Fan

- Fan plane z 2.35.
- Outer radius 0.664.
- Hub radius 0.208.
- 19 curved blades per engine.
- Blade axial depth 0.095.
- Blade root chord 0.120.
- Blade tip chord 0.073.
- Blade twist 28° at root, 12° at tip.
- Leading-edge radius 0.006.
- Blade material M06.
- Alternate adjacent blade roughness by ±0.025.

Each blade can be a curved ribbon with four radial rows and three chordwise columns on each face.

### Spinner profile

| z | Radius |
|---:|---:|
| 1.975 | 0.000 |
| 1.995 | 0.065 |
| 2.050 | 0.125 |
| 2.140 | 0.172 |
| 2.250 | 0.200 |
| 2.355 | 0.208 |
| 2.410 | 0.208 |

Material M03, with a narrow satin titanium base ring.

The spinner and blades are visible through shadow. There is no emissive disc in the intake.

## 5.4 Exhaust assembly

Axis height 2.46.

| z | Radius | Material |
|---:|---:|---|
| 8.300 | 0.907 | M01 |
| 8.435 | 0.901 | M01 |
| 8.470 | 0.896 | M04 |
| 8.500 | 0.892 | M07 |
| 8.625 | 0.874 | M07 |
| 8.780 | 0.850 | M07 |
| 8.900 | 0.829 | M07 |
| 8.950 | 0.815 | M07 |
| 8.945 | 0.775 | M07 |
| 8.910 | 0.747 | M06 |
| 8.740 | 0.715 | M06 |
| 8.480 | 0.665 | M06 |
| 8.220 | 0.612 | M04 |
| 7.980 | 0.580 | M04 |

Inside:

- 24 overlapping nozzle petals.
- Petals span z 8.13–8.78.
- Root radius 0.602.
- Tip radius 0.717.
- Each occupies 15° with approximately 1.2° overlap.
- Radial thickness 0.018.
- Gap depth 0.020.
- Four fastener groups at 45°, 135°, 225° and 315°, each containing three 0.014-radius heads.
- Recessed centre cone radius 0.238, extending from z 7.82 to 8.37.
- Black cavity closure at z 7.79.

Use subtle radial variation in metal finish. The lip should catch the sky and the ground as two different reflected bands.

Idle or landed engines remain entirely dark.

## 5.5 Cooling openings

### Upper aft extraction vent

Per engine, on the upper surface:

```text
z = 7.28 to 7.86
local x = -0.56 to +0.56
```

- Width 1.12.
- Longitudinal depth 0.58.
- Rounded end radius 0.17.
- Rear-facing opening height 0.115.
- Exposed recess depth 0.18.
- White outer lip thickness 0.045.
- Graphite internal walls.
- Four transverse vanes, 0.022 thick, staggered by 0.095.

### Outer shoulder vent

- z 3.20–4.54.
- Local outward X approximately 0.72–0.92.
- Y 3.02–3.31.
- Shape a narrow, softly tapered crescent.
- Maximum opening 0.105.
- Recess depth 0.14.
- Three short internal ribs.
- Interior M04, lip M01.

These two vents are sufficient. Keep the rest of the engine casing visually clean.

---

# 6. Wings

The wings should appear to have been sculpted from the engine shoulders. The span comes from broad, swept, continuously tapered surfaces.

## 6.1 Planform

The following table describes a single wing using absolute X. Mirror it across the centreline.

`zLE` and `zTE` are the leading and trailing edges. `yc` is the height of the reference chord near quarter chord. `T` is maximum full thickness.

| \|x\| | zLE | zTE | yc | T | Twist |
|---:|---:|---:|---:|---:|---:|
| 3.55 | 2.55 | 7.61 | 2.505 | 1.020 | +2.0° |
| 3.85 | 2.64 | 7.56 | 2.520 | 0.905 | +2.0° |
| 4.15 | 2.85 | 7.41 | 2.535 | 0.760 | +1.8° |
| 4.45 | 3.10 | 7.17 | 2.545 | 0.600 | +1.6° |
| 4.85 | 3.55 | 6.95 | 2.550 | 0.475 | +1.2° |
| 5.35 | 4.08 | 6.91 | 2.550 | 0.368 | +0.7° |
| 5.95 | 4.72 | 7.02 | 2.545 | 0.285 | +0.1° |
| 6.55 | 5.35 | 7.26 | 2.535 | 0.218 | −0.5° |
| 7.10 | 5.92 | 7.52 | 2.525 | 0.168 | −1.1° |
| 7.48 | 6.31 | 7.73 | 2.510 | 0.135 | −1.5° |
| 7.70 | 6.57 | 7.83 | 2.500 | 0.110 | −1.8° |
| 7.80 | 6.76 | 7.81 | 2.495 | 0.085 | −2.0° |

Round the last 0.10 of span into a closing elliptical edge, with the final aerofoil centreline at X 7.80.

The wing's most visible feature from above is the concave curve of the trailing edge where it leaves the nacelle.

## 6.2 Aerofoil coordinates

The following coordinates are dimensionless.

- `u` is chord fraction, leading edge 0, trailing edge 1.
- `upper` and `lower` are vertical offsets multiplied by the specified full thickness T.
- Linear interpolation between root and tip profiles is sufficient across the span, followed by smooth surface interpolation.

| u | Root upper | Root lower | Tip upper | Tip lower |
|---:|---:|---:|---:|---:|
| 0.000 | 0.000 | 0.000 | 0.000 | 0.000 |
| 0.008 | 0.135 | −0.105 | 0.115 | −0.095 |
| 0.025 | 0.255 | −0.200 | 0.242 | −0.191 |
| 0.060 | 0.380 | −0.285 | 0.365 | −0.293 |
| 0.120 | 0.486 | −0.363 | 0.468 | −0.381 |
| 0.200 | 0.553 | −0.405 | 0.540 | −0.425 |
| 0.300 | 0.583 | −0.417 | 0.560 | −0.440 |
| 0.400 | 0.565 | −0.408 | 0.535 | −0.430 |
| 0.500 | 0.508 | −0.370 | 0.473 | −0.388 |
| 0.600 | 0.428 | −0.311 | 0.390 | −0.323 |
| 0.700 | 0.330 | −0.245 | 0.298 | −0.254 |
| 0.800 | 0.225 | −0.175 | 0.202 | −0.180 |
| 0.900 | 0.116 | −0.103 | 0.105 | −0.110 |
| 0.965 | 0.048 | −0.052 | 0.049 | −0.055 |
| 1.000 | 0.017 | −0.017 | 0.022 | −0.022 |

For each station:

```text
chord = zTE - zLE
z = zLE + u * chord

y = yc
  + profileOffset * T
  - tan(twist) * (u - 0.25) * chord
```

Implement the leading edge as a continuous curved return. Round off the trailing edge with a minimum physical thickness of 0.009.

## 6.3 Root blending

Create a continuous blend into the nacelle from X 3.55 to 4.55.

- Start with an upper blend radius of 0.34.
- Reduce to 0.18 by X 4.30.
- End with zero additional displacement at X 4.65.
- Lower blend radius is approximately 70% of upper blend.
- Match the nacelle's longitudinal curvature through the root.

Avoid a visible rectangular root block or a straight extrusion emerging from the side of the engine.

## 6.4 Wing detailing

| Feature | Location | Construction |
|---|---|---|
| Graphite tip cap | X 7.48–7.80 | Follows complete profile, M03 |
| Leading-edge shield | X 4.65–7.48, u 0–0.045 | M01 with slightly lower roughness |
| Control surface | X 4.95–7.36, u 0.72–0.985 | 0.008 gap, M01 |
| Control hinge return | At u 0.72 | M04, depth 0.024 |
| Outer service seam | X 6.45 | Width 0.005 |
| Tip position light | X 7.69, z 7.04 | Flush 0.105 × 0.025 lens |

Elevon movement:

- Pitch input ±12°.
- Roll contribution ±16°.
- Maximum combined deflection ±21°.
- Rotate around the curved hinge line with a small segmented approximation.

Keep the wing level in the parked state.

---

# 7. Dorsal stabilizers

Two elegant swept fins grow out of the nacelle crowns. These are deliberately small compared with the original ship's tall fins.

## 7.1 Fin stations

For each fin, the following table gives centre-plane X, height, leading edge, trailing edge and full thickness.

| y | \|x centre\| | zLE | zTE | T |
|---:|---:|---:|---:|---:|
| 3.53 | 3.130 | 3.85 | 6.95 | 0.290 |
| 3.67 | 3.150 | 4.08 | 6.92 | 0.260 |
| 3.80 | 3.175 | 4.35 | 6.88 | 0.225 |
| 4.00 | 3.220 | 4.70 | 6.84 | 0.192 |
| 4.25 | 3.285 | 5.05 | 6.86 | 0.157 |
| 4.50 | 3.355 | 5.40 | 6.96 | 0.125 |
| 4.75 | 3.435 | 5.78 | 7.12 | 0.101 |
| 4.98 | 3.525 | 6.20 | 7.34 | 0.080 |
| 5.12 | 3.590 | 6.52 | 7.51 | 0.063 |
| 5.18 | 3.625 | 6.78 | 7.57 | 0.049 |
| 5.20 | 3.640 | 7.04 | 7.53 | 0.032 |

The outward cant is gradual. The root appears almost vertical with a slight outward sweep near the tip.

## 7.2 Fin aerofoil

Use the following symmetrical profile, displacing in X perpendicular to the fin centre surface.

| Chord fraction | Root half-thickness factor | Tip half-thickness factor |
|---:|---:|---:|
| 0.000 | 0.000 | 0.000 |
| 0.015 | 0.175 | 0.160 |
| 0.050 | 0.305 | 0.290 |
| 0.100 | 0.395 | 0.385 |
| 0.200 | 0.472 | 0.470 |
| 0.300 | 0.500 | 0.500 |
| 0.450 | 0.468 | 0.460 |
| 0.600 | 0.381 | 0.370 |
| 0.750 | 0.252 | 0.245 |
| 0.900 | 0.115 | 0.110 |
| 1.000 | 0.025 | 0.035 |

Additional details:

- Root fillet radius 0.16, fading over 0.28 vertically.
- Graphite leading-edge cover, first 0.105 of local chord.
- Cover widens to 0.18 of the chord near the tip.
- Entire final 0.065 of height graphite.
- Rudder seam at 0.69 chord from Y 3.95 to 5.05.
- Rudder movement ±14°.
- All remaining surfaces M01.

The fins should have a soft, almost continuous reflection crossing the nacelle shoulder and flowing upward into the white fin.

---

# 8. Exterior panel detailing, lights and identification

## 8.1 Panel hierarchy

Use three levels of panel detail.

| Level | Width | Depth | Application |
|---|---:|---:|---|
| Structural division | 0.010–0.014 | 0.010–0.018 | Major hull modules, doors |
| Service panel | 0.005–0.008 | 0.004–0.008 | Removable covers |
| Fine joint | 0.002–0.004 | Shader only | Small assembly seams |

All significant seams terminate at another joint, a material boundary, an edge or a functional component.

### Hull panel map

| Feature | Location |
|---|---|
| Bow maintenance division | z −9.60, wrapping around the lower nose |
| Forward avionics access | z −8.85 to −7.65, underside, X ±0.58 |
| Cockpit side removable cover | z −5.15 to −3.72, Y 1.25–1.91 |
| Main cockpit structural ring | z −3.00, blended into swept pillar |
| Roof maintenance panel | z −2.20 to 4.50, X ±0.90, corner R0.22 |
| Forward belly equipment cover | z −3.20 to −0.65, X 0.48–1.69 each side |
| Cargo bulkhead division | z 2.20 |
| Cargo underside access | z 3.05–5.48, X ±0.82 |
| Stern shell division | z 6.12 |
| Ramp exterior perimeter | z 6.40, full hatch shape |

The side cockpit cover gets two flush 0.074 × 0.038 stainless recessed latches. They sit 0.015 below the surface.

### Nacelle panel map

- Full intake separation at z 2.18.
- Curved maintenance joint at z 3.08, distorted smoothly around the upper shoulder vent.
- Engine access panel between z 3.25 and 5.60, local outer side, Y 1.88–3.02.
- Fin base service panel following the root with 0.12 clearance.
- Thermal casing seam at z 7.24.
- Exhaust isolation joint at z 8.47.
- Gear door perimeter in the underside.

Use a maximum of six small exposed fasteners on each primary engine access cover.

## 8.2 Burnt-orange accent

A single tapered mark underneath each lounge window.

Project these boundary points onto the hull.

| z | Bottom y | Top y |
|---:|---:|---:|
| −3.46 | 1.765 | 1.765 |
| −3.26 | 1.765 | 1.855 |
| −2.92 | 1.770 | 1.885 |
| −1.80 | 1.790 | 1.885 |
| 0.00 | 1.830 | 1.885 |
| 1.25 | 1.866 | 1.888 |
| 1.58 | 1.882 | 1.882 |

Material M09.

Apply it as a paint mask with a very small clear-coat change. It has no significant physical thickness.

Two additional orange details per engine:

- An orientation tab on the outboard intake shoulder, centred at z 2.68, Y 2.37, 0.29 long and 0.065 high.
- A small aft position marker centred at z 8.05, Y 2.46, 0.18 long and 0.068 high.

Keep total orange coverage below approximately 1.5% of the visible exterior area.

## 8.3 Lighting

### Recessed nose optics

Two housings, one per side.

Projected aperture in Z/Y:

```text
(-9.24, 1.275)
(-9.07, 1.230)
(-8.58, 1.235)
(-8.42, 1.320)
(-8.39, 1.425)
(-8.64, 1.440)
(-9.02, 1.390)
```

- Rounded recess depth 0.082.
- Housing material M04.
- Seal M05.
- Outer clear lens M10.
- Two projector lenses per housing, radius 0.061 and 0.048.
- Internal reflector M11.
- Light colour 4100 K.
- Main beam aimed 5° down and 8° outward.
- Parked daytime state off.

### Other exterior lighting

| Light | Position | Size |
|---|---|---|
| Ramp courtesy pair | X ±0.97, Y 3.31, Z 6.42 | Ø0.055 |
| Ramp footlights | X ±0.97, Y 1.27, Z 6.43 | 0.080 × 0.022 |
| Gear inspection light | Above each main strut | Ø0.048 |
| Navigation markers | Wingtip inset | 0.105 × 0.025 |
| Aft marker | Fin tip trailing edge | Ø0.025 |

Use subdued red and green only when navigation lamps are powered. The unlit lenses are dark smoked glass.

The vehicle needs very little visible artificial illumination in daylight.

---

# 9. Articulated landing gear

Use three independent landing assemblies. The hull remains level while each foot solves against its own ground height.

The visible geometry should carry the load through recognisable mechanical paths.

## 9.1 Contact positions and ground sampling

| Gear | X | Z |
|---|---:|---:|
| Nose | 0.00 | −6.85 |
| Left main | −2.75 | 2.85 |
| Right main | 2.75 | 2.85 |

For each foot, obtain the terrain height `g` independently.

```text
-0.70 <= g <= +0.50
```

The nominal swivel centre lies 0.15 above the contact surface.

```text
F = (footX, g + 0.15, footZ)
```

For sloping terrain, sample the centre and at least four corners of the pad. Fit a local support plane and rotate the pad to its normal. Correct the swivel height for the rotated pad geometry so all contact points remain above terrain.

## 9.2 Foot construction

Each main foot is a low, slightly asymmetric ski.

Local coordinates relative to the foot swivel, with positive longitudinal direction aft:

| Local z | Half-width | Bottom y | Top y |
|---:|---:|---:|---:|
| −0.640 | 0.000 | −0.075 | −0.060 |
| −0.590 | 0.170 | −0.110 | −0.035 |
| −0.480 | 0.285 | −0.145 | −0.010 |
| −0.250 | 0.330 | −0.150 | 0.005 |
| 0.180 | 0.330 | −0.150 | 0.005 |
| 0.400 | 0.290 | −0.147 | −0.012 |
| 0.535 | 0.190 | −0.125 | −0.040 |
| 0.600 | 0.000 | −0.100 | −0.067 |

Use rounded transverse sections, exponent approximately 3.0.

Parts:

| Part | Dimensions | Finish |
|---|---|---|
| Structural shoe | 1.24 × 0.66 footprint | M03 |
| Lower wear pad | 1.04 × 0.55 × 0.028, R0.030 | M05 |
| Swivel housing | R0.125, height 0.090 | M06 |
| Ball joint | R0.079 | M11 |
| Twin support cheeks | 0.032 thick, 0.16 high | M06 |
| Retaining pin | R0.029, length 0.24 | M11 |

Nose foot is the same shape scaled to 0.88 longitudinally and 0.82 laterally. Keep its swivel height at 0.15.

Foot articulation:

- Pitch ±22°.
- Roll ±18°.
- Yaw ±12°.
- Nose foot may additionally turn ±25° about the steering axis.

Allow a small independent compliance of approximately 0.018 at the lower wear pad.

## 9.3 Main landing gear geometry

Each main gear uses a folding upper link, a genuine rigid trailing arm and an adjustable oleo attached to the trailing arm.

All points below are written as `(y,z)` in the local main gear plane at X = ±2.75.

### Fixed deployed pivots

| Point | y | z | Function |
|---|---:|---:|---|
| U | 1.260 | 2.850 | Upper trunnion |
| A | 1.310 | 3.350 | Oleo upper eye |
| B | 1.300 | 3.700 | Drag brace anchor |
| F | g + 0.150 | 2.850 | Foot swivel |

The moving knee is K.

| Rigid link | Pin-to-pin length |
|---|---:|
| Upper arm U–K | 0.990 |
| Trailing arm K–F | 0.940 |

The trailing arm runs aft from K to F.

### Exact main leg solve

For the deployed configuration, U and F share the same Z coordinate.

```text
d = U.y - F.y

a = (0.990² - 0.940² + d²) / (2*d)

b = sqrt(max(0, 0.990² - a²))

K.y = U.y - a
K.z = U.z - b
K.x = U.x
```

The negative Z branch keeps the knee forward of the contact foot.

The lower oleo eye P is located 73% along the trailing arm.

```text
P = K + 0.73 * (F - K)
oleoLength = length(A - P)
```

The drag brace attaches to point Q, 55% down the upper link.

```text
Q = U + 0.55 * (K - U)
braceLength = length(B - Q)
```

Use an overlapping, locking telescopic brace between B and Q.

### Verified positions

| Ground g | Knee y | Knee z | Oleo length | Brace length |
|---:|---:|---:|---:|---:|
| −0.70 | 0.328 | 2.515 | 1.727 | 1.172 |
| 0.00 | 0.662 | 2.061 | 1.246 | 1.336 |
| +0.50 | 0.876 | 1.938 | 0.957 | 1.375 |

The rigid links stay at their specified lengths, and the foot remains at the specified Z position throughout the range.

### Main leg parts

| Part | Geometry | Material |
|---|---|---|
| Trunnion | X-axis cylinder R0.105 × 0.36 | M06 |
| Upper link cheeks | Two tapered B/L sections, 0.990 long, 0.052 thick, 0.125–0.085 deep | M03 |
| Upper link separation | 0.205 centre-to-centre | — |
| Knee bearings | R0.083 × 0.042 each side | M06 |
| Knee pin | R0.037 × 0.315 | M11 |
| Trailing arm | Tapered box-section loft, length 0.940, 0.155 × 0.135 reducing to 0.115 × 0.095 | M06 |
| Trailing arm edge radius | 0.018 | — |
| Lower fork | Twin 0.034 cheeks at F | M06 |
| Oleo outer barrel | R0.085, length 0.655 | M06 |
| Intermediate sleeve | R0.067, length 0.650 | M11 |
| Inner piston | R0.048, length 0.640 | M11 |
| Barrel end cap | R0.095, length 0.048 | M03 |
| Wiper rings | R0.075 and 0.056, length 0.022 | M05 |
| Oleo end eyes | R0.071, width 0.105 | M06 |
| Drag brace | Two nested 0.072 × 0.060 rounded box sections | M06 |
| Drag lock collar | 0.118 × 0.105 × 0.072 | M03 |
| Hydraulic hose | R0.010 swept curve | M05 |

Place the oleo in the central plane, between the paired upper-link cheeks. Place the drag brace 0.155 outboard of the leg plane using matching extended pivot pins.

The three nested oleo stages accommodate the large travel without scaling the metal barrels themselves.

## 9.4 Nose gear

The nose leg is a forward-raked telescoping oleo with a separate drag brace.

Use the following points:

| Point | Coordinates |
|---|---|
| N, upper pivot | (0, 1.015, −6.120) |
| F, foot swivel | (0, g + 0.150, −6.850) |
| B, drag brace anchor | (0, 0.990, −7.750) |
| Q, brace moving eye | N + 0.62(F − N) |

The nose strut length is:

```text
L = sqrt((0.865 - g)² + 0.730²)
```

Its forward inclination from vertical is:

```text
angle = atan2(0.730, 0.865 - g)
```

| Ground g | Strut length | Brace length |
|---:|---:|---:|
| −0.70 | 1.727 | 1.510 |
| 0.00 | 1.132 | 1.284 |
| +0.50 | 0.816 | 1.194 |

Use a three-stage oleo for the nose as well.

| Part | Size | Material |
|---|---|---|
| Upper trunnion | R0.092 × 0.31 | M06 |
| Outer barrel | R0.082 × 0.650 | M06 |
| Intermediate sleeve | R0.064 × 0.645 | M11 |
| Inner rod | R0.045 × 0.640 | M11 |
| Upper wiper | R0.074 × 0.024 | M05 |
| Lower wiper | R0.054 × 0.022 | M05 |
| Steering collar | R0.077 × 0.095 | M03 |
| Lower fork cheeks | 0.030 × 0.170 × 0.090 | M06 |
| Drag brace | Twin nested members, 0.068 × 0.052 | M06 |
| Drag brace pins | R0.025 | M11 |
| Hydraulic hose | R0.009 | M05 |

The upper bearing and lower fork should rotate as the leg changes inclination. Never stretch a cylinder in all three axes.

## 9.5 Oleo extension algorithm

The following can drive both nose and main oleos.

Let `L` be the calculated eye-to-eye distance.

```text
Lmin = 0.800
travel = clamp(L - Lmin, 0, 0.955)

extension1 = travel * 0.50
extension2 = travel * 0.50
```

The outer body remains attached to the upper eye. Translate the intermediate sleeve by `extension1` and the piston by `extension1 + extension2` along the strut axis.

At maximum travel each sliding stage retains approximately 0.16 of overlap. Hide the internal ends with dark annular wipers.

## 9.6 Scissor links

Add functional torque links to all three oleos.

Use two short scissor assemblies per leg, one across each telescoping stage.

For each stage, define endpoints on the corresponding sleeves:

```text
axial separation = 0.110 + stageExtension
link length = 0.320
```

Each pair comprises two rigid 0.320 links sharing an elbow.

Given endpoints C and D:

```text
v = D - C
middle = (C + D) * 0.5

offset = sqrt(0.320² - (length(v) * 0.5)²)

elbow = middle + perpendicular * offset
```

Choose an outward-facing perpendicular in the plane of each scissor.

- Link width 0.035.
- Link thickness 0.018.
- End radius 0.018.
- Pivots R0.017.
- Side offset from strut axis 0.095.
- First pair on one side of the oleo.
- Second pair on the opposite side.
- Use M06 plates and M11 pins.

The two assemblies should visibly fold when the corresponding sleeves retract.

## 9.7 Landing gear doors and retraction

### Main gear bays

Each engine has a lower inboard gear recess.

```text
Centre X = ±2.75
Z = 1.72 to 4.92
Width = 0.94
Interior bay roof Y = 1.97
```

The external door surfaces are trimmed from the nacelle underside and shoulder fairing.

Use two main leaves per side.

- Each approximately 0.465 wide.
- Thickness 0.028.
- Recessed seam 0.009.
- Hinge axis parallel to Z.
- Open angle 88°.
- Internal face M03.
- Exterior face matches the local cladding.
- Include a short 0.22-wide secondary door above the trailing-arm pivot.

For stowage, use a sliding trunnion carriage that translates aft and upward before the final door closure.

After retracting the leg to its compressed state, interpolate `t` from 0 to 1.

```text
U.y = 1.26 + 0.55*t
U.z = 2.85 + 1.06*t

d = lerp(0.61, 0.35, t)

F.y = U.y - d
F.z = U.z
```

Recalculate K with the same two-link solver.

Move A and B by the same carriage displacement as U.

At full stow:

```text
U = (1.810, 3.910)
K = (1.497, 2.971)
F = (1.460, 3.910)
```

The folded foot lies longitudinally inside the bay. Rotate its swivel to align the shoe with the bay floor.

Provide a dedicated hollow lower fairing around the retracted mechanism and trim the bay against the calculated swept volume. The aft duct transitions above this space.

### Nose bay

```text
X = ±0.44
Z = −8.00 to −5.82
Bay roof Y = 1.105
```

- Two 0.435-wide longitudinal door leaves.
- Thickness 0.025.
- Exterior follows the belly.
- Doors open 92°.
- Upper hinge pins recessed 0.035.
- Small actuator rods R0.012.

Compress the oleo to approximately 0.816 and rotate it forward about N until nearly horizontal.

Nominal final swivel location:

```text
(0, 0.960, -6.934)
```

Fold the drag brace alongside the strut. The nose shoe faces downward in the bay, with its bottom around Y 0.81.

### Animation sequence

| Phase | Normalized time |
|---|---:|
| Doors open | 0.00–0.18 |
| Foot unload and centre | 0.12–0.25 |
| Oleo retracts | 0.20–0.48 |
| Main carriage moves or nose pivots | 0.40–0.82 |
| Mechanical uplock engages | 0.82–0.88 |
| Doors close | 0.84–1.00 |

Total retraction time 2.8 seconds. Deployment takes 3.2 seconds.

Use cubic easing. Slow the mechanism slightly near locks.

## 9.8 Uneven ground behaviour

During landing:

1. Sample all three support points independently.
2. Keep the vehicle's local Y axis aligned to the desired planetary up vector.
3. Solve each assembly against its corresponding terrain height.
4. Smooth the final 0.08 of compression with critical damping.
5. Orient each foot to its local contact plane.
6. Check the hull, ramp and engine undersides against surrounding terrain.

If a rock intersects the belly between the gear positions, raise the whole vehicle sufficiently to clear it and solve again, subject to available extension. Reject a landing site that cannot satisfy both hull clearance and support travel.

Use the deployed geometry strictly as the visual mechanism. For a real-time toy, the actual support solver can be three independent raycast or shape-cast constraints.

---

# 10. Rear hatch and ramp

The rear hatch is a rounded pressure opening framed by two engine pods.

## 10.1 Opening

```text
Centre X = 0
Z = 6.40
Bottom Y = 1.15
Top Y = 3.35
Clear half-width = 1.05
```

Use a rounded rectangle.

- Top corner radius 0.245.
- Bottom corner radius 0.055.
- Clear width through the main walking region 2.10.
- Upper horizontal edge at Y 3.35.

Build concentric offset contours.

| Element | Width | Depth | Material |
|---|---:|---:|---|
| Interior reveal | 0.095 | 0.130 | M12 |
| Inner structural ring | 0.080 | 0.095 | M03 |
| Compression gasket | 0.030 | 0.026 | M05 |
| Outer shadow reveal | 0.024 | 0.040 | M04 |
| White transom moulding | 0.115 | 0.065 | M01 |

The total outer frame width is approximately 2.79.

## 10.2 Ramp geometry

The open ramp requires a surface length of:

```text
sqrt(3.20² + 1.15²) = 3.40037
```

Its nominal slope is 19.77°.

A rigid 3.40 m panel cannot close into the specified 2.20 m opening. Use a **two-stage telescopic ramp whose upper section also forms the pressure hatch**.

### Upper leaf

- Physical length 2.20.
- Full width 2.085.
- Structural thickness 0.122.
- Corner geometry matches the closed hatch.
- Hinge axis X through `(0,1.15,6.40)`.
- Exterior M01 with lower graphite protective section.
- Interior walking surface M21.

### Lower leaf

- Physical length 1.82.
- Full width 1.945.
- Thickness 0.073.
- Deployed visible length 1.20037 on level ground.
- Remaining overlap 0.61963.
- Nests into upper leaf.
- Nose radius 0.035.
- Last 0.19 tapers to 0.018 thickness.
- Two individually pivoting ground pads, width 0.28.

At the joint, add a 0.16-long hinged transition plate to eliminate the step between the two walking surfaces.

### Dynamic calculation

For terrain height `gr` at the ramp toe:

```text
drop = 1.15 - gr

angle = atan2(drop, 3.20)
totalLength = sqrt(3.20² + drop²)

visibleLower = totalLength - 2.20
```

| Toe ground height | Ramp length | Slope |
|---:|---:|---:|
| −0.70 | 3.696 | 30.03° |
| 0.00 | 3.400 | 19.77° |
| +0.50 | 3.265 | 11.48° |

The lower leaf retains at least 0.32 m of overlap across these extremes.

Walk collision should use one continuous inclined plane with a short eased transition at each end.

### Ramp surface

- Central dark graphite nonslip insert.
- Rib spacing 0.042.
- Rib height 0.0025.
- Side curbs 0.058 wide and 0.025 high, M11.
- Two dark drain slots at 0.12 and 0.88 of width.
- Three recessed locking hooks per side.
- Two enclosed hinge motors, one at each lower jamb.
- No upright handrails or luminous strips.

---

# 11. Interior structure

The interior must be built as carefully as the exterior. The vertical extent between the roof and the headliner provides room for structure, ducts, acoustic treatment and lighting.

## 11.1 Clear interior widths

Define the nominal free half-width `W(z)`:

```text
Cockpit:
W(z) = 1.02 + 0.83 * ((z + 7.50) / 4.50)
for -7.50 <= z <= -3.00

Lounge:
W(z) = 1.85
for -3.00 <= z <= 2.20

Cargo:
W(z) = 1.65
for 2.20 <= z <= 6.40
```

These are clear finished wall positions before the specified furniture is installed.

Structure and glazing reveals should extend outward from these dimensions.

## 11.2 Floor build-up

| Layer | Vertical extent | Material |
|---|---|---|
| Structural floor beams | Y 0.94–1.05 | M03 |
| Floor pan | Y 1.05–1.085 | M06 |
| Insulation and services | Y 1.085–1.126 | M04 |
| Finish substrate | Y 1.126–1.140 | M13 |
| Finished surface | Y 1.140–1.150 | Room-specific |

Keep Y 1.15 consistent through all three rooms. Door thresholds should add no more than 0.006 above the walking plane.

## 11.3 Lounge wall and ceiling section

The following is the positive-X half of the finished interior section. Mirror it.

| X | Y |
|---:|---:|
| 0.000 | 3.500 |
| 0.600 | 3.495 |
| 1.050 | 3.480 |
| 1.350 | 3.447 |
| 1.535 | 3.390 |
| 1.665 | 3.300 |
| 1.765 | 3.170 |
| 1.825 | 3.020 |
| 1.850 | 2.860 |
| 1.850 | 2.020 |
| 1.850 | 1.310 |
| 1.850 | 1.150 |

The window removes the corresponding section of the side liner. The reveal then reaches outward to meet the exterior window.

- Ceiling M14.
- Upper return M12.
- Lower wall M15.
- Sill M12 with a 0.027 radius.
- Toe strip M11, 0.025 high and 0.006 proud.

Construct the headliner in transverse upholstered panels with junctions at:

```text
z = -3.00, -1.78, -0.54, 0.70, 1.92, 2.20
```

The visible reveal between ceiling panels is 0.007. It is the same warm colour as the lining, approximately 12% darker.

## 11.4 Cargo wall and ceiling section

| X | Y |
|---:|---:|
| 0.000 | 3.500 |
| 0.800 | 3.495 |
| 1.220 | 3.460 |
| 1.420 | 3.390 |
| 1.560 | 3.260 |
| 1.630 | 3.090 |
| 1.650 | 2.925 |
| 1.650 | 1.150 |

- Lower walls M13.
- Upper liner M12.
- Ceiling M12.
- Floor M22.
- Ceiling service panel divisions at z 3.25, 4.60 and 5.85.
- Corner treatment R0.055 minimum.

At z 6.12–6.40, blend the interior into the rear hatch surround.

## 11.5 Cockpit liner

Use the following variables:

```text
W = cockpit half-width
H = min(3.50, crownClearance)
```

The centre ceiling remains Y 3.50 throughout the occupied standing region, reducing slightly where required at the forward end.

| X | Y |
|---:|---:|
| 0.00 W | H |
| 0.48 W | H − 0.018 |
| 0.76 W | H − 0.065 |
| 0.90 W | H − 0.145 |
| 0.98 W | H − 0.260 |
| 1.00 W | H − 0.410 |
| 1.00 W | 1.150 |

Trim this liner against the windshield opening. The actual interior sidewall remains low beneath the window.

Below the window:

- 0.13-high oak inlay.
- Mushroom-coloured lower wall panels.
- Satin nickel floor junction.
- Soft graphite dashboard and upper sill.

## 11.6 Forward archway

Location z −3.00.

```text
Clear width = 2.16
Bottom = 1.15
Top = 3.34
Upper corner radius = 0.31
Lower corner radius = 0.045
```

Parts:

| Part | Dimensions | Finish |
|---|---|---|
| Structural bulkhead | 0.115 thick | M13 |
| Front oak veneer | 0.018 thick | M16 |
| Rear oak veneer | 0.018 thick | M16 |
| Inner reveal | 0.105 deep, R0.032 | M16 |
| Inner metal reveal | 0.009 wide | M11 |
| Floor threshold | 2.16 × 0.006 × 0.055 | M11 |

Use a single continuous arch extrusion. Keep its grain predominantly vertical along the faces.

## 11.7 Cargo-to-lounge sliding door

Location z 2.20.

```text
Clear half-width = 0.85
Opening height = 2.16
Opening bottom = 1.15
Opening top = 3.31
Top corner radius = 0.22
```

Two pocket doors, each:

- Width 0.875.
- Height 2.185.
- Thickness 0.054.
- Outer edge radius 0.018.
- Finished oak face M16.
- Structural edge M13.
- Thin black compression seal.
- Centre gap 0.006 when closed.

Closed leaf centres:

```text
X = ±0.4375
Y = 2.2425
Z = 2.20
```

The wall has only 0.80 m per side between the aperture and the cargo liner. Allow the final part of each pocket to enter the unoccupied volume behind the finished side liner, out to approximately X ±1.76.

Move each centre outward by 0.87 to open.

Add a recessed finger pull on each leaf, 0.026 wide, 0.145 high and 0.014 deep. Use M11.

Use a concealed overhead track and a recessed floor guide.

Opening time 0.95 seconds. Closing time 1.10 seconds.

---

# 12. Lounge furniture

All furniture dimensions below are in the original ship's coordinate system. The bounding footprints preserve the requested walk-around layout.

## 12.1 Round table

Centre X −1.20, Z −0.40. Radius 0.55.

The table is a simple, beautifully milled circular object with a fluted pedestal.

| Part | Centre or extent | Size | Radius/bevel | Material |
|---|---|---|---|---|
| Tabletop | (−1.20,1.904,−0.40) | R0.550 × 0.052 | R0.019 | M16 |
| Underside return | (−1.20,1.865,−0.40) | R0.490 × 0.032 | R0.012 | M17 |
| Pedestal core | (−1.20,1.510,−0.40) | R0.167 × 0.680 | R0.012 | M17 |
| Upper collar | Y 1.838 | R0.205 × 0.036 | R0.009 | M11 |
| Lower collar | Y 1.180 | R0.196 × 0.056 | R0.009 | M11 |
| Floor attachment | Y 1.158 | R0.215 × 0.016 | R0.005 | M06 |

Pedestal fluting:

- 32 vertical oak ribs.
- Each 0.020 wide.
- Radial projection 0.012.
- Edge radius 0.004.
- Height 0.638.
- Slightly darker gaps between the ribs.

Use continuous wood grain across the top, with a separate circumferential edge band.

Tabletop height 1.93, or 0.78 above the deck.

## 12.2 Plant

Footprint:

```text
X = -1.85 to -1.18
Z = -2.65 to -1.98
```

Centre approximately `(−1.515, −2.315)` in X/Z.

Use a compact, naturally branching plant with elongated leaves.

### Pot profile

| y | Radius |
|---:|---:|
| 1.150 | 0.159 |
| 1.168 | 0.176 |
| 1.220 | 0.180 |
| 1.650 | 0.187 |
| 1.710 | 0.192 |
| 1.735 | 0.184 |
| 1.735 | 0.165 |
| 1.704 | 0.162 |

- Pot M23.
- Soil disc at Y 1.695, radius 0.160, M24.
- Small base ring M11, height 0.012.

The principal stem uses a tapered swept tube.

```text
(-1.515, 1.69, -2.315) r .025
(-1.530, 1.96, -2.335) r .021
(-1.495, 2.22, -2.310) r .016
(-1.545, 2.48, -2.285) r .011
(-1.510, 2.76, -2.300) r .005
```

Add 12–16 branches, 0.13–0.29 long, branching in alternating directions. End the tallest shoot around Y 2.97.

Use approximately 160 curved leaf patches:

- Length 0.052–0.105.
- Width 0.015–0.032.
- Four to six triangles per leaf.
- Slight central fold.
- Random orientation within an organised branching pattern.
- M25 and M26 in approximately equal proportions.

Keep the plant inside its specified footprint.

## 12.3 Bunk/daybed

Footprint:

```text
X = 0.92 to 1.85
Z = -0.15 to 1.80
```

Centre X 1.385, Z 0.825.

| Part | Centre | Size X × Y × Z | Bevel | Material |
|---|---|---|---:|---|
| Inset plinth | (1.425,1.211,0.825) | 0.770 × 0.122 × 1.790 | 0.018 | M17 |
| Oak carcass | (1.385,1.325,0.825) | 0.930 × 0.286 × 1.950 | 0.045 | M16 |
| Mattress support | (1.385,1.475,0.825) | 0.900 × 0.045 × 1.920 | 0.021 | M17 |
| Mattress | (1.385,1.590,0.825) | 0.910 × 0.205 × 1.920 | 0.077 | M18 |
| Fitted cover | (1.385,1.667,0.825) | 0.920 × 0.075 × 1.930 | 0.034 | M18 |
| Pillow | (1.390,1.797,1.493) | 0.710 × 0.185 × 0.430 | 0.086 | M19 |
| Folded throw | (1.385,1.745,0.265) | 0.910 × 0.066 × 0.580 | 0.028 | M20 |

The pillow should be a soft superellipsoid with a very shallow central depression.

The throw should be a curved patch draped over the inner mattress edge, descending to Y 1.54 near X 0.92. Add a slightly irregular hem and 0.035-long fringe at one end.

Two under-bed drawers face toward the aisle.

- Drawer fronts centred at Z 0.340 and 1.310.
- Each 0.914 long, 0.195 high, 0.024 thick.
- Face X 0.924.
- Edge radius 0.010.
- Recessed horizontal pull 0.165 × 0.018.
- Drawer gap 0.005.

The bunk has no luminous trim.

## 12.4 Galley

Footprint:

```text
X = 0.94 to 1.85
Z = -2.48 to -0.37
```

Centre X 1.395, Z −1.425.

Finished counter height Y 2.055, or 0.905 above deck.

| Part | Centre | Size X × Y × Z | Bevel | Material |
|---|---|---|---:|---|
| Toe recess | (1.455,1.208,−1.425) | 0.790 × 0.116 × 1.990 | 0.018 | M17 |
| Cabinet body | (1.407,1.609,−1.425) | 0.866 × 0.766 × 2.066 | 0.025 | M16 |
| Countertop | (1.395,2.025,−1.425) | 0.910 × 0.060 × 2.110 | 0.025 | M12 |
| Counter underside shadow | (1.405,1.985,−1.425) | 0.885 × 0.014 × 2.075 | 0.004 | M17 |
| Forward end panel | (1.405,1.606,−2.448) | 0.865 × 0.750 × 0.040 | 0.018 | M16 |
| Aft end panel | (1.405,1.606,−0.402) | 0.865 × 0.750 × 0.040 | 0.018 | M16 |
| Window backsplash | (1.826,2.103,−1.425) | 0.038 × 0.105 × 2.055 | 0.016 | M12 |

### Drawer fronts

Two cabinet bays centred at Z −1.945 and −0.905.

Each bay has three drawer fronts centred at:

```text
Y = 1.355, 1.605, 1.852
```

Each front:

- X centre 0.963.
- Size 0.034 × 0.232 × 1.012.
- Corner radius 0.009.
- Oak M16 with grain running along Z.
- Shadow gap 0.006.
- Recessed upper finger channel 0.016 high, 0.021 deep.
- Channel lining M17.

### Sink

- Centre `(1.420, 2.050, −1.955)`.
- Opening 0.475 × 0.550 in X/Z.
- Plan corner radius 0.065.
- Depth 0.175.
- Bowl corner radius 0.045.
- Bowl M11.
- Drain R0.032 at `(1.48,1.879,−1.955)`.
- Counter lip 0.006.

### Faucet

Swept circular tube, R0.016, M11.

```text
(1.735,2.055,-1.955)
(1.735,2.265,-1.955)
(1.715,2.355,-1.955)
(1.645,2.405,-1.955)
(1.555,2.398,-1.955)
(1.495,2.340,-1.955)
(1.495,2.285,-1.955)
```

- Faucet base R0.034 × 0.045.
- Lever R0.007 × 0.080.
- Aerator R0.019 × 0.026.

### Cooking surface

- Centre `(1.395,2.058,−0.915)`.
- 0.555 × 0.012 × 0.680.
- Corner radius 0.045.
- Glass M27.
- Two fine circular burner markings R0.125 and R0.105.
- Marking width 0.0015.
- One flush rotary control R0.026.
- No always-on graphics.

The galley should read as fitted joinery with one continuous countertop.

## 12.5 Lounge floor

- Quarter-sawn oak boards running longitudinally.
- Board width 0.145.
- Joint width 0.002.
- Subtle alternate tone variation of 2–4%.
- No simulated large cracks or nail heads.

Runner:

```text
Centre = (0.09, 1.155, -0.34)
Width = 1.02
Length = 4.56
Thickness = 0.010
Corner radius = 0.042
```

Material M28 with a woven border 0.032 wide. The runner is flush enough to walk across without a collision step.

---

# 13. Cockpit furniture and controls

## 13.1 Pilot's chair

The chair's base is at the required `(0,1.15,−5.75)`.

The design should have a sculpted outer shell with a distinct upholstered insert. It must remain recognisable from the lounge.

### Base and suspension

| Part | Centre | Dimensions | Finish |
|---|---|---|---|
| Floor mounting ring | (0,1.165,−5.750) | R0.315 × 0.030 | M11 |
| Dark inner ring | (0,1.190,−5.750) | R0.270 × 0.032 | M03 |
| Lower pedestal | (0,1.280,−5.750) | R0.152 × 0.170 | M06 |
| Sliding piston | (0,1.380,−5.750) | R0.109 × 0.155 | M11 |
| Upper cradle | (0,1.450,−5.750) | 0.430 × 0.085 × 0.410, R0.036 | M03 |
| Suspension dampers | X ±0.168 | R0.022 × 0.195 | M06/M11 |

Add eight mounting bolts evenly spaced at radius 0.280, each R0.010.

### Seat cushion

```text
Centre = (0,1.562,-5.815)
Size = 0.565 × 0.155 × 0.555
Bevel radius = 0.065
Material = M29
```

Create a shallow 0.020 seating depression and slightly raised side bolsters.

### Back shell

Loft through the following horizontal sections.

| y | Half-width | Front z | Rear z | Corner exponent |
|---:|---:|---:|---:|---:|
| 1.430 | 0.225 | −5.820 | −5.490 | 2.4 |
| 1.520 | 0.300 | −5.810 | −5.410 | 2.8 |
| 1.650 | 0.354 | −5.770 | −5.355 | 3.1 |
| 1.820 | 0.365 | −5.690 | −5.325 | 3.2 |
| 2.020 | 0.335 | −5.625 | −5.290 | 3.2 |
| 2.180 | 0.305 | −5.565 | −5.265 | 3.0 |
| 2.290 | 0.271 | −5.520 | −5.255 | 2.7 |
| 2.340 | 0.220 | −5.465 | −5.265 | 2.3 |

Use a smooth superellipse in each horizontal plane.

- Outer shell M12.
- Edge return thickness 0.025.
- Lower rear insert M03 from Y 1.46–1.72.
- Upholstered front insert M29, thickness 0.058–0.085.
- Fine welt seam 0.0035 radius.
- Secondary stitching spacing 0.006.

### Headrest

- Two metal pins at X ±0.102.
- Pin radius 0.012.
- Pins from Y 2.275 to 2.430.
- Centre `(0,2.447,−5.410)`.
- Size 0.410 × 0.205 × 0.175.
- Radius 0.075.
- Material M29.
- Rear seam inset 0.017 from perimeter.

### Rear handle

A recessed rounded slot in the shell:

```text
Centre = (0,2.203,-5.255)
Width = 0.254
Height = 0.062
Depth = 0.039
Corner radius = 0.029
```

Material M04 with an ivory perimeter return.

This small detail is particularly important in the view from the lounge.

### Armrests

Each side:

| Part | Centre | Size | Radius | Material |
|---|---|---|---:|---|
| Support | (±0.323,1.680,−5.705) | 0.070 × 0.260 × 0.310 | 0.030 | M12 |
| Cushion | (±0.354,1.828,−5.815) | 0.135 × 0.083 × 0.380 | 0.035 | M29 |
| Hinge | (±0.325,1.733,−5.570) | R0.044 × 0.080 | 0.010 | M06 |

The right armrest contains a small sidestick.

- Base `(0.354,1.880,−5.940)`.
- Base radius 0.044.
- Grip height 0.130.
- Grip radius 0.023.
- Slight 10° rearward rake.
- Thumb switch R0.009.
- M03 grip, M11 pivot ring.

The left armrest has a short recessed throttle slider 0.115 long with a satin metal thumb tab.

## 13.2 Dashboard

The dashboard is a shallow curved bridge across the front of the flight deck.

Build one half from these transverse stations and mirror it.

| \|x\| | z front | z rear | Bottom y | Top y |
|---:|---:|---:|---:|---:|
| 0.00 | −6.850 | −6.350 | 1.635 | 2.080 |
| 0.30 | −6.840 | −6.340 | 1.630 | 2.075 |
| 0.60 | −6.800 | −6.305 | 1.620 | 2.060 |
| 0.90 | −6.700 | −6.230 | 1.600 | 2.035 |
| 1.10 | −6.560 | −6.105 | 1.575 | 1.995 |
| 1.25 | −6.320 | −5.920 | 1.550 | 1.940 |
| 1.32 | −6.020 | −5.680 | 1.520 | 1.900 |

Trim outer stations to the actual cockpit liner where necessary. Continue toward the side sills with a smoothly diminishing section.

Cross-section:

- Top surface convex by 0.024.
- Front edge radius 0.045.
- Rear brow radius 0.032.
- Bottom return radius 0.026.
- Instrument face tilted approximately 15° upward toward the pilot.
- Dashboard top M30.
- Instrument face M03.
- Lower casing M15.
- A continuous 0.012 satin metal edge at the lower return.

### Instrument displays

Use three slightly curved, flush-mounted display surfaces.

| Display | Centre X | Approx. centre Y | Z | Width | Height |
|---|---:|---:|---:|---:|---:|
| Left | −0.655 | 1.868 | −6.315 | 0.415 | 0.235 |
| Centre | 0.000 | 1.891 | −6.350 | 0.745 | 0.255 |
| Right | 0.655 | 1.868 | −6.315 | 0.415 | 0.235 |

- Corner radius 0.018.
- Glass M27.
- Recess 0.008.
- Bezel 0.012.
- Display cover thickness 0.004.
- Side displays rotated approximately 8° inward.

Suggested display contents:

- Left attitude, velocity and altitude.
- Centre contour map with flight path.
- Right bearing, propulsion state and landing clearance.

Draw these procedurally using signed-distance lines, simple arcs, tick marks, contours and text.

Use muted warm white `#E0D7BE`, soft amber `#C99654`, and a dark graphite background. Normal emission should be readable in daylight without producing bloom.

### Physical switches

Each side of the console:

- Two rotary controls at nominal X ±0.963, Y 1.785 and 1.895.
- Radius 0.026, projection 0.028.
- Knurled edge M11.
- Three recessed rocker switches further outboard.
- Each switch 0.022 × 0.044.
- Gap 0.010.
- Dark switch surround M04.
- Small engraved white indications.

No oversized coloured blocks.

## 13.3 Side consoles and jump seats

Side console:

- Follows the interior wall between z −6.15 and −3.30.
- Depth into the cockpit up to 0.13.
- Top Y 1.84 at front, reducing to 1.76 at rear.
- Oak fascia height 0.115.
- Upper surface M30.
- Lower panels M15.
- Narrow satin nickel floor trim.

Trim the console wherever it meets the jump-seat envelope.

### Jump seats

Each occupies X 0.78–1.45 in absolute value, Z −4.60 to −3.90.

| Part | Centre | Size X × Y × Z | Radius | Material |
|---|---|---|---:|---|
| Base | (±1.115,1.285,−4.220) | 0.535 × 0.230 × 0.520 | 0.040 | M03 |
| Seat pan | (±1.115,1.430,−4.270) | 0.635 × 0.075 × 0.575 | 0.035 | M12 |
| Cushion | (±1.115,1.527,−4.290) | 0.640 × 0.135 × 0.570 | 0.060 | M29 |
| Seatback | (±1.115,1.804,−3.998) | 0.610 × 0.600 × 0.145 | 0.060 | M12 |
| Back cushion | (±1.115,1.818,−4.080) | 0.545 × 0.515 × 0.090 | 0.042 | M29 |
| Fold hinge | (±1.115,1.438,−4.025) | R0.035 × 0.540 | 0.008 | M06 |

Add restrained graphite belts with small metal buckles.

The seat pans can fold upward in the unoccupied state. Keep their folded geometry within the same footprint.

Cockpit flooring is dark heather flatweave M31.

---

# 14. Cargo bay

The cargo compartment is more utilitarian than the lounge but still deliberately designed. It should look good when visible from outside in the warm pool of hatch lighting.

## 14.1 Suit locker

Footprint:

```text
X = −1.65 to −1.08
Z = 3.20 to 5.40
```

| Part | Centre | Size X × Y × Z | Radius | Material |
|---|---|---|---:|---|
| Outer cabinet | (−1.365,2.207,4.300) | 0.570 × 2.114 × 2.200 | 0.050 | M13 |
| Recessed plinth | (−1.408,1.205,4.300) | 0.464 × 0.110 × 2.105 | 0.015 | M03 |
| Upper cap | (−1.365,3.262,4.300) | 0.565 × 0.050 × 2.180 | 0.021 | M12 |
| Internal back | (−1.626,2.225,4.300) | 0.024 × 1.960 × 2.095 | 0.008 | M03 |

Divide into four narrow vertical door leaves, at:

```text
Z = 3.481, 4.027, 4.573, 5.119
```

Each:

- Centre X −1.098.
- Centre Y 2.229.
- Size 0.036 × 1.955 × 0.532.
- Edge radius 0.017.
- M32.
- Perimeter gap 0.006.
- Finger pull 0.028 × 0.176, depth 0.018.
- Pull height 2.03.
- Hinge hardware concealed.

For an opening animation, hinge the outer leaves toward the wall and use a bifold connection between paired leaves. This avoids blocking the central aisle with a large door.

Internal details:

- Three dividers, 0.018 thick.
- Helmet shelf at Y 2.82, thickness 0.024.
- Hanging rail along Z, radius 0.012 at Y 2.77.
- Boot tray at Y 1.30.
- Two dark flexible straps per suit position.
- Small warm courtesy lamp in the top lip, visible only when open.

## 14.2 Cargo rack and cases

Footprint:

```text
X = 1.02 to 1.65
Z = 3.25 to 5.20
```

### Rack

| Part | Centre | Size | Material |
|---|---|---|---|
| Base tray | (1.335,1.193,4.225) | 0.630 × 0.086 × 1.950 | M06 |
| Centre shelf | (1.335,1.947,4.225) | 0.630 × 0.064 × 1.950 | M06 |
| Shelf wear insert | (1.335,1.984,4.225) | 0.592 × 0.012 × 1.890 | M05 |
| Vertical rails | X 1.610, Z 3.29 and 5.16 | 0.052 × 1.610 × 0.055 | M06 |
| Rear restraint rail | X 1.611, Y 2.495 | 0.045 × 0.060 × 1.850 | M06 |

Use R0.012 on all rack edges.

### Lower cases

Two cases centred at:

```text
(1.335, 1.573, 3.755)
(1.335, 1.573, 4.695)
```

Each:

- Overall size 0.565 × 0.650 × 0.885.
- Main body radius 0.045.
- M33.
- Lid height 0.110.
- Lid gap 0.008.
- Reinforced corner blocks 0.055 × 0.095 × 0.055, M03.
- Two 0.038-wide dark retention bands around the case.
- Two recessed satin latches on the aisle face.
- One recessed handle 0.18 × 0.055.
- Feet 0.015 high, M05.

### Upper cases

Two cases centred at:

```text
(1.335, 2.270, 3.755)
(1.335, 2.270, 4.695)
```

Each:

- Overall size 0.545 × 0.545 × 0.840.
- Body bevel 0.043.
- Similar construction to the lower cases.
- Slightly lighter material variant.
- Short black retaining strap over the upper surface.

A few small mechanical latches here give the ship scale and credibility when viewed from the ramp.

## 14.3 Cargo floor

- M22 nonslip charcoal-beige floor.
- Two longitudinal load rails at X ±0.91.
- Width 0.045, depth 0.008.
- Rail material M06.
- Recessed tie-downs at z 2.72, 3.84, 4.96 and 6.02.
- Each tie-down is a flush 0.085 × 0.060 rounded rectangle with a small folding metal ring.

Keep the walking surface uninterrupted between the rails.

---

# 15. Materials and shader specification

All base colours in this table are sRGB. Roughness, metallic and clear coat are normalized values.

The metal colours are starting values for a metallic PBR workflow. Dielectrics use an ordinary approximately 0.04 normal-incidence reflectance unless a specific glass model is supplied.

## 15.1 Exterior materials

| ID | Material | Base colour | Roughness | Metalness | Coat |
|---|---|---|---:|---:|---:|
| M01 | Warm porcelain hull | `#E8E4D9` | 0.285 | 0.00 | 0.38 |
| M02 | Graphite belly coating | `#34383B` | 0.430 | 0.10 | 0.12 |
| M03 | Satin graphite | `#303438` | 0.320 | 0.32 | 0.18 |
| M04 | Deep cavity black | `#121518` | 0.610 | 0.04 | 0.00 |
| M05 | Black elastomer | `#222426` | 0.740 | 0.00 | 0.00 |
| M06 | Dark machined alloy | `#656967` | 0.320 | 0.88 | 0.04 |
| M07 | Warm heat-resistant titanium | `#928A7D` | 0.275 | 0.94 | 0.03 |
| M08 | Smoked cabin glass | `#353F43` | 0.075 | 0.00 | 0.75 |
| M09 | Burnt-orange paint | `#B65325` | 0.305 | 0.00 | 0.35 |
| M10 | Clear optical lens | `#DDE4E1` | 0.045 | 0.00 | 0.90 |
| M11 | Brushed nickel | `#B9B6AC` | 0.265 | 0.95 | 0.05 |

## 15.2 Interior materials

| ID | Material | Base colour | Roughness | Metalness | Coat |
|---|---|---|---:|---:|---:|
| M12 | Warm ivory solid surface | `#DED6C5` | 0.345 | 0.00 | 0.20 |
| M13 | Warm structural composite | `#B8AFA0` | 0.470 | 0.00 | 0.08 |
| M14 | Oatmeal acoustic headliner | `#D2C5AE` | 0.820 | 0.00 | 0.00 |
| M15 | Mushroom wall panels | `#998D7D` | 0.565 | 0.00 | 0.04 |
| M16 | Pale quarter-sawn oak | `#BC966C` | 0.420 | 0.00 | 0.12 |
| M17 | Oak end grain and recesses | `#886545` | 0.490 | 0.00 | 0.08 |
| M18 | Oatmeal linen | `#CABDA5` | 0.855 | 0.00 | 0.00 |
| M19 | Cream pillow fabric | `#DDD1B9` | 0.865 | 0.00 | 0.00 |
| M20 | Clay woven throw | `#A36E53` | 0.875 | 0.00 | 0.00 |
| M21 | Ramp nonslip graphite | `#424344` | 0.705 | 0.06 | 0.00 |
| M22 | Cargo floor | `#77736A` | 0.690 | 0.05 | 0.00 |
| M23 | Matte ceramic | `#D5CCB7` | 0.625 | 0.00 | 0.05 |
| M24 | Soil | `#47392B` | 0.950 | 0.00 | 0.00 |
| M25 | Leaf green | `#556442` | 0.595 | 0.00 | 0.04 |
| M26 | Leaf underside | `#818461` | 0.695 | 0.00 | 0.00 |
| M27 | Instrument glass | `#171B1B` | 0.115 | 0.00 | 0.58 |
| M28 | Woven runner | `#B5A68D` | 0.900 | 0.00 | 0.00 |
| M29 | Dune saddle leather | `#B38A62` | 0.475 | 0.00 | 0.08 |
| M30 | Charcoal leather | `#403C37` | 0.535 | 0.00 | 0.04 |
| M31 | Flight deck carpet | `#494642` | 0.915 | 0.00 | 0.00 |
| M32 | Suit locker graphite | `#514E47` | 0.475 | 0.15 | 0.08 |
| M33 | Cargo case composite | `#8C887E` | 0.545 | 0.05 | 0.04 |

## 15.3 Shader inputs

Ideally supply the shader with:

```text
materialID
objectLocalPosition
objectLocalNormal
surfaceTangent
surfaceCoordinates
bakedAO
curvature
partVariation
edgeDistance
```

Store component-local coordinates so procedural grain, brushing and fabric weave move with articulated objects.

### Painted hull

M01, M02, M03 and M09.

- Very fine clear-coat microstructure.
- Roughness variation ±0.012.
- Broad panel-to-panel colour variation up to 1.5%.
- Narrow, soft reflected highlights.
- Extremely faint orange-peel effect at millimetre scale.
- Curvature-derived wear only at exposed service edges.
- Limit colour variation to prevent a mottled appearance.

Clear-coat roughness for M01 approximately 0.17.

### Metallic parts

M06, M07 and M11.

Use directional brushing aligned with manufacturing direction.

- Revolved components use circumferential brushing.
- Pistons use axial highlights.
- Flat handles use brushing along their longest dimension.
- Fine variation at 0.0003–0.0012 physical spacing.
- Anisotropy strength 0.25–0.45 when supported.

Add a mild warm-to-cool oxidation variation to the exhaust interior. Keep the outer lip clean.

### Wood

For M16 and M17, construct the wood using local coordinates aligned to the grain.

A suitable starting function:

```text
u = acrossGrain
v = alongGrain

warp = 0.0025 * noise(11*u, 0.8*v)
     + 0.0008 * noise(35*u, 2.2*v)

growth = sin(2*pi*(u + warp)/0.0065)

fine = noise(380*u, 5*v)

woodValue = 1
          + 0.035*growth
          + 0.045*fine
          + 0.025*noise(20*u, 0.7*v)
```

This gives a fine, relatively straight oak grain. Add occasional darker narrow pores.

Use lower contrast on large cabinetry faces and slightly more contrast on the table edge and end grain.

Preserve grain alignment across paired drawer fronts.

### Leather

M29 and M30:

- Small-scale cellular noise, size 0.0008–0.0025.
- Normal perturbation equivalent to approximately 0.0001 in height.
- Roughness variation ±0.035.
- Slightly polished cushion contact areas.
- Fine darker seam channels.
- Stitching geometry or a procedural stitch pattern with a 0.006 pitch.

Avoid a strong noise pattern visible from across the room.

### Fabric

M14, M18, M19, M20, M28 and M31:

- Two crossed thread directions.
- Thread pitch 0.00065–0.0014.
- Gentle fabric sheen at grazing angles.
- Very low-frequency mottling, approximately 3%.
- Fine normal variation.
- Filter microscopic detail out with distance to prevent shimmer.

The runner can use a slightly coarser 0.002 weave.

### Glass

M08:

- IOR 1.49.
- Exterior roughness 0.075.
- Approximate visible transmission 72–78%.
- Very slight neutral smoke absorption.
- Fresnel reflections from the environment.
- Stronger tint toward the upper perimeter.
- Dark ceramic border around the glass.

For a simplified real-time implementation, use a physically inspired transparent layer with reflection probes and separate interior/exterior shading treatment. Avoid stacking several transparent surfaces over the same aperture.

The view from inside should retain the meadow's original colour.

## 15.4 Panel lines

Use explicit geometry for large structural gaps and shader lines for the finer joints.

For a line of signed distance `d`:

```text
groove = 1 - smoothstep(
    halfWidth,
    halfWidth + pixelFilterWidth,
    abs(d)
)
```

Use the groove to:

- Reduce albedo by 20–45%.
- Increase roughness slightly.
- Introduce a small inward normal perturbation.
- Add a fine highlight to one side of the return.

Fine seams on white paint should look warm grey. Only actual cavities should approach black.

## 15.5 Wear

This is a well-maintained exploration craft.

Concentrate wear at:

- Ramp toe and walking surface.
- Landing feet.
- Lower leading edge of gear doors.
- Cargo rails.
- Case corners.
- Door latches.
- Engine exhaust interior.
- Pilot armrests.

The exterior white shell should remain approximately 98% pristine at normal viewing distance.

---

# 16. Interior and exterior lighting

The quality of the interior is highly dependent on the lighting.

## 16.1 Lounge

Six recessed downlights.

| X | Y | Z |
|---:|---:|---:|
| −1.03 | 3.451 | −2.34 |
| 1.03 | 3.451 | −2.34 |
| −1.03 | 3.451 | −0.72 |
| 1.03 | 3.451 | −0.72 |
| −1.03 | 3.451 | 1.06 |
| 1.03 | 3.451 | 1.06 |

Per fixture:

- Outer bezel diameter 0.064.
- Inner opening diameter 0.043.
- Recess depth 0.027.
- Bezel M11, darkened bronze variant.
- Internal baffle M04.
- Diffuser warm frosted ivory.
- Colour temperature 2850 K.
- Nominal output 80–110 lumens.
- Beam angle around 65°.

Add concealed indirect illumination at the upper sidewall returns. The actual emitter should be hidden behind a 0.042-deep lip.

The visible effect should be a modest wash across the curved ceiling.

## 16.2 Cockpit

- Two recessed ceiling reading lamps at X ±0.72, Y 3.395, Z −4.36.
- One indirect lamp beneath each dashboard return.
- Low-intensity console illumination, 3000 K.
- Dim instrument lighting automatically in darkness.
- Prevent bright interior lights from producing opaque windshield reflections.

## 16.3 Cargo

Four recessed lamps at X ±0.82 and Z 3.35, 5.57.

- Y approximately 3.44.
- 3000 K.
- Diameter 0.071.
- Nominal output 125 lumens each.

Two additional small fixtures in the upper hatch reveal illuminate the ramp surface.

### Day/night behaviour

During the day, reduce cabin lighting to roughly 25–35% intensity when the sun is bright. Permit the interior lights to become visually dominant in the evening.

Use gentle exposure adaptation when the player moves through the hatch.

---

# 17. Ambient occlusion and shading

Baked AO is especially valuable for a model with no painted texture maps.

Bake it into per-vertex channels or a second mesh attribute, using more samples near joints.

| Region | Approx. AO radius | Strength |
|---|---:|---:|
| Broad exterior hull | 0.45 | 0.15 |
| Nacelle fillets | 0.30 | 0.30 |
| Intake and exhaust | 0.60 | 0.55 |
| Exterior panel recesses | 0.045 | 0.30 |
| Landing gear | 0.12 | 0.40 |
| Interior room corners | 0.35 | 0.30 |
| Cabinet intersections | 0.09 | 0.40 |
| Upholstery seams | 0.025 | 0.22 |
| Console buttons | 0.030 | 0.35 |

Apply AO primarily to ambient and indirect lighting. Let direct sunlight illuminate exposed surfaces normally.

Separate the moving components before baking. A closed-door shadow should disappear when the door slides open. The same applies to landing gear, ramp, folding seats and movable controls.

Use small procedural contact shadows where moving parts meet static geometry.

---

# 18. Mesh budget

A useful target for the highest-detail version is approximately **128,000 triangles**, including the interior.

| Assembly | Target triangles |
|---|---:|
| Main exterior hull and lower cladding | 9,500 |
| Windshield, windows and reveals | 6,000 |
| Both nacelle casings and blends | 9,000 |
| Intake fans and spinner assemblies | 6,000 |
| Exhausts and vents | 6,000 |
| Wings and elevons | 5,000 |
| Dorsal stabilizers | 2,400 |
| Exterior access panels, lights and seals | 4,000 |
| Three landing assemblies and doors | 15,000 |
| Rear hatch and ramp | 4,800 |
| Interior shell and floor | 7,500 |
| Bulkheads and sliding doors | 3,400 |
| Pilot chair | 6,500 |
| Console and instruments | 5,500 |
| Jump seats | 3,500 |
| Table and plant | 4,300 |
| Galley | 6,000 |
| Bunk | 4,300 |
| Cargo rack, cases and locker | 6,500 |
| Interior light fixtures and trim | 3,000 |
| Additional bevels and transitions | 8,000 |
| **Total** | **125,700** |

### Suggested tessellation

- Hull section: 64–80 vertices around circumference.
- Longitudinal hull rings: approximately 60–80 including interpolated rings.
- Nacelle section: 48–56 vertices.
- Nacelle longitudinal rings: 32–44.
- Engine lips: 48–64 radial segments.
- Table: 48 radial segments.
- Major landing cylinders: 16–20 radial segments.
- Small pins: 8–12 radial segments.
- Large furniture bevels: three or four segments.
- Small furniture bevels: two segments.
- Interior upholstery: adaptive tessellation around corners and bolsters.

Reserve the highest budgets for the canopy outline, engine mouths, wing leading edges, pilot chair, and mechanisms visible from ground level.

### Lower-detail versions

| Level | Triangle target | Reduction |
|---|---:|---|
| LOD0 | 125,700 | Full walkable ship |
| LOD1 | 75,000 | Simplified hardware, retained major interior |
| LOD2 | 32,000 | Simplified interior silhouettes and engine cavities |
| LOD3 | 11,000 | Exterior silhouette, basic glass and engine geometry |

Do not simplify away the wing root blends or the curvature of the windshield until the lowest level.

---

# 19. Collision and implementation order

Use separate collision primitives and simplified collision surfaces.

### Interior navigation

- Preserve deck height Y 1.15.
- Preserve room widths and furniture footprints.
- Give the table a cylindrical collision shape R0.55.
- Use rounded or chamfered collision boxes for the bed and galley.
- Keep the plant collision limited to its container and designated footprint.
- Keep the cockpit centre clear behind the pilot chair.
- Use the open arch and sliding doorway dimensions directly.
- Use a single continuous ramp collision plane, with eased ends.

### Recommended build sequence

1. **Generate the main hull and room clearance volumes.** Check the deck, wall and ceiling envelopes with no decorative geometry.
2. **Cut the windshield, side windows and rear hatch.** Validate the seated eye and standing interior views.
3. **Generate the nacelles and their shoulder blends.** Establish the two circular engine axes.
4. **Generate wings and fins.** Inspect the silhouette from front, side, top and rear using a neutral grey material.
5. **Build and animate the landing gear.** Test independent ground heights before finishing the lower fairings.
6. **Build the hatch and telescopic ramp.**
7. **Build the finished interior liner, bulkheads and doors.**
8. **Install the furniture.** Start with the pilot chair and galley because these have the greatest visual influence.
9. **Add functional exterior details, engine internals and panel joints.**
10. **Apply material IDs, procedural shading, lighting and AO.**
11. **Check the five concept camera views and adjust surface curvature before adding further detail.**

### Reference camera positions

These are useful starting points for comparing the generated model against the concepts.

| View | Camera position | Look-at point | Vertical FOV |
|---|---|---|---:|
| Front exterior | (15.8,5.6,−19.0) | (0,2.35,−0.45) | 32° |
| Rear exterior | (−14.5,5.1,18.2) | (0,2.30,2.75) | 34° |
| Lounge forward | (0,2.75,2.02) | (0,2.35,−4.90) | 58° |
| Cockpit forward | (0,2.77,−3.13) | (0,2.12,−6.70) | 56° |
| Seated pilot | (0,2.38,−5.91) | (0,2.24,−10.0) | 65° |

The exterior camera positions may be adjusted to suit the visible terrain and aspect ratio.

---

# 20. The five things that matter most

## 1. The silhouette must survive a completely untextured render

Before adding a single panel line, render the entire vehicle in one neutral material under a large soft light.

The rounded chisel nose, continuous crown, muscular engine shoulders, swept wing planform and curved dorsal fins should already make a desirable object.

If the silhouette is weak, adding machinery will only make it busier.

## 2. Spend the geometry on transitions

The most valuable polygons on this ship are those joining one large surface to another.

In descending order of importance:

- Windshield to brow.
- Engine housing to wing.
- Nacelle to pressure hull.
- Fin to engine crown.
- Belly to sidewall.
- Upholstered seat to outer shell.

A smooth highlight should travel over each continuous transition without suddenly breaking direction. Intentional gaps should have a dark return and a controlled radius on both edges.

This is the strongest visual distinction between a premium vehicle and a collection of primitives.

## 3. Give machinery real depth

An intake needs a thick lip, a narrowing duct, a recessed fan, curved blades and a spinner. An exhaust needs nested shells, metal thickness, internal shadows and a dark throat.

The same principle applies to landing gear, door surrounds, window reveals, drawer handles and instrument bezels.

A few centimetres of actual depth can do more for credibility than dozens of decorative surface features.

## 4. Use restraint in materials and lighting

The exterior has three dominant visual materials:

- Warm white ceramic paint.
- Graphite technical surfaces.
- Brushed and heat-resistant metal.

Burnt orange is a small identifying mark.

The interior has its own carefully related family of pale oak, bone, saddle leather, oatmeal linen and charcoal.

Let light enter through the large windows. Let the sky reflect in the curved roof. Let metal edges catch small highlights. Keep the lighting fixtures quiet.

The landscape outside the windows should be the most colourful thing in the cabin.

## 5. Make every object feel manufactured

Every object needs an understandable thickness, attachment, opening method or structural purpose.

The chair has a shell, cushion, mounting plate and suspension. The drawers have an inset plinth, shadow gaps and concealed pulls. The ramp has an actual place to go when closed. The feet swivel and the scissor links articulate. The cockpit controls are within reach.

The player will spend much more time near this ship than a viewer spends looking at a concept image. Those small, consistent decisions make it feel like a real possession.

---

**Final design target:** Vela should look graceful from across a valley, mechanically convincing from underneath its engines, and comfortable enough inside that the player occasionally leaves it parked somewhere beautiful simply to sit in the cabin and look out of the window.