# Graphing Expansions after K6

Date: 2026-12-31. Status: **on the roadmap, decided by the owner on 2026-12-31. Nothing is specified or built.** Each part gets its own specification first, with the literature read in full, mock sheets for what is seen, and the owner's choices.

The [roadmap](graphing-roadmap.md) up to K6 makes graphs correct. This document lists the new kinds of things that Graphing will draw, measure and move afterwards. The owner treats 2D and 3D as engines, not as simple graphers: every object can be drawn, measured, moved, and used by another row.

## 1. Decisions

All by the owner, 2026-12-31.

| Decision | Note |
| --- | --- |
| **3D is expanded after K6, and all kinds matter:** implicit surfaces, parametric surfaces, curves in space, solids, and the curve where two surfaces meet | 3D today draws only z = f(x, y) and complex maps |
| **2D is expanded after K6 too** | §4, part D |
| **Data plots are a new capability:** one measured quantity against another | They start from measurements, not from a formula |
| **Readings from live sensors come later** | Data is typed or imported first |
| **Draggable geometry is delayed:** "sharing its experience is hard and needs time, not the code itself" (spelling corrected) | Simple points and segments still come first, in the shared base, because simulations need them |
| **Data plots come after geometry** | The last of the six parts |
| **Bar and pie charts are left out** | They belong to statistics |
| **Simulations get Graphing's own numerical solver, in Rust** | Equation's planned solver finds formulas; most moving systems, such as a double pendulum, have no usable one |

## 2. Order

| Part | Built | Needs |
| --- | --- | --- |
| **A** | Shared base | K6; the shared input layer (K7) for the way rows are typed |
| **B** | 3D: the kinds, the endless world, light and surroundings | A |
| **C** | Simulation, in 2D and 3D | A; B for motion in space |
| **D** | The rest of 2D | A |
| **E** | Draggable geometry | A, D |
| **F** | Data plots | A; C for simulations shown as data |

Measuring (length, area, volume, distance, tangents, curvature) is built with each kind, not as a part of its own.

The exact flat-curve steps X4 to X6b come after part B. The cost, told to the owner: proved crossings of two flat curves arrive later.

## 3. Where Graphing stands today

- **2D:** curves (explicit, implicit, parametric, polar, piecewise), inequalities, typed points, complex maps, sliders and functions shared between rows.
- **3D:** one surface z = f(x, y) per row, and complex maps. The ground is endless, but a surface is one patch, as wide as the graph's limits or its own bounds. Moving the camera computes no new surface.
- **Light:** one light from the sky and the ground, one from the sun, one nearly matte material, no shadows. The satin look and the contour lines are already planned ([the look](graphing-look.md)).
- **Missing:** named points and shapes as rows, vectors, vector fields, motion over time, tables, units, error bars and fits.

## 4. The parts

### A. Shared base

Rows that name things and use each other (dependent definitions): points, vectors, lists, segments, simple shapes and labels. The order of rows does not matter, and a change updates everything that depends on it. A row that cannot be computed says so in its own place.

### B. 3D

**Kinds:** the five of §1; then planes, spheres and polyhedra, slices, and vector fields in space.

**Two ways to show space:**
- **Endless:** pieces of the surface are computed wherever the person goes, fine near the camera and coarser far away, so memory stays limited.
- **Box:** a fixed range with numbered edges, for exact reading and printing.

**Light and surroundings,** the most useful first:
1. soft shading in valleys, and a shadow on the ground
2. a light the person can move, or one that follows the camera
3. a cutting plane and glass surfaces, to see inside solids
4. lines from a point to the ground and the walls, to read its position
5. stripe reflections and colours by curvature, which show bumps the eye misses
6. high-quality pictures and files for 3D printing

The heavier effects get a lighter version on phones.

### C. Simulation

Motion over time from equations of change, such as a pendulum: starting values, a running clock with Play, trails, and events such as a bounce. The error of each step is controlled.

### D. The rest of 2D

Vector and slope fields, streamlines, contour and heat maps, and shading between curves.

### E. Draggable geometry

Points, lines, circles and polygons that keep their relations while a point is dragged.

### F. Data plots

- **A table** with units, calculated columns (such as T²) and file import. Any column can go on either axis.
- **Error bars and fits** that say how uncertain each fitted number is, and show what the fit misses.
- **Tools on the plot:** slope, area, several runs together, a second y axis, log scales.
- **Simulations as data:** any simulated quantity against any other.
- **Every curve that agrees with the measurements and their errors,** beside the best fit (the "Guaranteed fit to data" candidate of the roadmap's §2.3).

Example: a pendulum's period² against its length is a straight line, and its slope gives g.

## 5. What others do

First survey, 2026-12-31: agents read the public documentation, partly as extracts of long pages. Every fact is checked again before a specification uses it. Nothing is copied.

| Program | What it draws beyond ours | A stated weakness |
| --- | --- | --- |
| Equation.io | dependent rows, live simulations, implicit and parametric surfaces, solids, vector fields, data and fits | fixed time steps; in systems, "small solution branches may be missed" |
| GeoGebra | dependent objects, geometry in 2D and 3D, differential equations solved ahead over a fixed time (`NSolveODE`) | — |
| Mathematica | implicit surfaces, solids, slices, volume maps, streamlines; measuring and intersecting regions | `ContourPlot3D` can "miss features"; `RegionPlot3D` finds only regions with volume |
| MATLAB | volume slices, stream tubes, many solvers with events | events are found by sign changes, so an even number of crossings can be missed |
| Maple | intersection curves of surfaces, volumes between surfaces, geometry facts, solvers with events | `implicitplot3d` "does not detect discontinuities" |
| PASCO Capstone | fits, areas and extra y axes on measured data | how its axes are chosen is not confirmed: its help pages did not load |

What we can do better is trust: say what is proved, and mark what is undecided.

## 6. Open

1. **Exact methods for 3D.** The exact tier (X1 to X7) covers one variable and flat curves only. Sharp points and self-crossings of surfaces need new research; some places may honestly stay undecided.
2. **Three variables in the kernel.** K1's batches take any number of box symbols by their format. That K1 and K3 work well with three is not tested.
3. **Numbers far from the origin.** Graphics cards compute with about 7 digits, so an endless world needs its positions counted from the camera.
4. **X4 to X6b against parts C to F.** They come after B; whether before C or beside it is not decided.
5. **Methods for simulation:** which solvers, how stiff systems are handled, and how events are proved not to be missed.
6. **The older Statistics page** names regression among its subjects, and it is one of the workspaces still to be rebuilt. How data plots and that page relate is the owner's choice.
