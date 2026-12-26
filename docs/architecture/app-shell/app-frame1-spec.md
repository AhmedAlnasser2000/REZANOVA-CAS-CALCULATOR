# APP-FRAME1: the app's frame, tabs, menus and phone layout

Date: 2026-12-26. Status: **built**, F0 to F5 (decided by the owner on 2026-12-25 and 2026-12-26). One branch, one pull request, one commit per step, each on the owner's word.

## 1. Why

The owner named the empty bands around the app a critical design issue that had lasted for months. Measured before the work:
- the graph had 45% of a 1440 × 810 window, 27% of a phone's screen and 21% of a phone on its side;
- the ☰ menu opened 530 to 770 px from its button, and a tab's "…" menu always under the first tab;
- Equation and Integration had the same icon, and a new graph was called "Untitled Graph".

## 2. Decisions (owner)

| Subject | Decision |
| --- | --- |
| Frame | Edge to edge, slim one-line tabs, thin lines instead of boxes |
| Icons | Coloured: x= blue (Equation), curve green (Graphing), ∫ violet (Integration), notebook amber. Guide, History and Settings grey |
| Names | A new tab has its workspace's name; "Graphing 2" from the second on. A small card with the first formulas when the mouse rests on a tab |
| "+" and ☰ | "+" lists Equation, Graphing, Integration and Notebook. ☰ keeps Guide, History, Settings, Support and the workspaces being rebuilt |
| What opens | Compact, at the button that was pressed; rows grow to finger size on touch screens |
| Analyze | Beside the graph on a computer and on a phone on its side; a sheet from the bottom on an upright phone |
| Phone | The graph fills the screen and the list is a sheet from the bottom. One title bar; a tap on it lists the open tabs |
| Complex | "Domain color / 2×2 components" goes into the toolbar, only with Complex or Both; on a phone inside the "Complex ▾" list. Its text and the GPU sign go to the bottom line |
| Settings and History | The "REZANOVA CAS" band goes. On a phone: Settings has a dropdown on top, History's days move into "Date range", and the bottom line goes |
| Clean look | On all pages: no boxes in boxes, clear headings at the left, one size for each kind of text, names left and controls right, colour only where it says something, the result preview only on the settings pages it belongs to. Each page is drawn first and waits for the owner's word |
| Answers | In Equation and Integration an answer is plain and larger. The pale plate always means "type here" |
| Guide, Symbols | A list grouped by use, on a computer and a phone: the symbol drawn, its meaning, what to type, and the keyboard page of its key (a phone names its own pages). Symbols whose keys belong to workspaces being rebuilt are folded at the end |
| Guide, Search | Plain rows; each says in which part of the article the word was found |
| 3D spaces | Studio, Day, Evening and Dark, 3D only, with an endless ground that fades into the horizon. A new graph opens with Studio, the last choice is remembered, and the choice stands in the toolbar's Theme list. The first 3D view is lower, so the horizon shows |
| A wrong key in the 3D controls | The app says why and offers the matching key actions on the spot; the other way round it points to the mouse row. The heading "What does what" becomes "Keys and mouse actions" |
| Search box | Later, as its own step |
| Tabs come back (2026-12-26) | Always: after a reload and after the browser or the computer was closed. The same tabs, order, names, formulas and view. They stay in this browser on this device |
| Closing a tab with work | It closes at once. The tab line says "Graphing 2 closed, Undo", beside "+" and ☰, so it covers nothing. On a phone the note stands in the list where the tab was. "Close others" gives one note for all |
| Closed tabs | The last ten are in the "+" list, each with its first formula |
| Privacy | In Settings: the switch "Remember my open tabs", on at first, and the button "Forget closed tabs". Off, the app starts with one empty tab each time |

Our own calls, told to the owner without objection: Ctrl+K opens the "+" list; a renamed tab keeps its name; a name shortens before its number; an unsaved notebook's title inside the page stays "Untitled Notebook".

## 3. Steps

| Step | Content | State |
| --- | --- | --- |
| F0 | Drawings of every page and phone state | approved 2026-12-26 |
| F1 | Frame and tabs | built |
| F2 | One look for everything that opens, own dropdowns and tips, the tab card, the clean look, the key messages | built |
| F3 | Graphing on a computer: flat inside, Analyze beside the graph, the complex switch in the toolbar | built |
| F3b | The 3D spaces | built |
| F4 | The phone | built |
| F5 | Fresh-eyes test, review, planted faults, speed, final checks | built |
| F6 | Formulas with i and roots keep their value (owner, 2026-12-26: before the pull request) | built |
| F7 | Tabs that come back, and closed tabs that can be brought back (owner, 2026-12-26: before the pull request) | built |
| F8 | A notebook keeps its last words when the page is left (owner, 2026-12-26: before the pull request) | built |
| F9 | Graphing keeps up on a computer without a graphics card (owner, 2026-12-26: fix the two tests that failed on `main` too) | built |
| F10 | Every key of the maths keyboard has its own symbol, and MathLive's version stays (owner, 2026-12-26) | built |

## 4. F1 as built

- **Frame.** The shell is a column: the tab strip, then the page with all the height that is left. The fixed heights (`100vh - 154px` and its variants) are gone. Equation and Integration scroll under the strip, which stays on the screen; the other pages are exactly the window's height.
- **Strip.** `--tab-strip-height`: 39 px, and 47 px on touch screens.
- **Placing.** `src/components/anchored-layer.ts` puts a layer under its button, or above it when there is more room there, and never past the window's edge. Notebook did this first; its code moved there and Notebook uses it. `AnchoredMenu` adds the menu's keys, closing, and focus back on the button.
- **Names.** The first free of "Graphing", "Graphing 2", and so on. Automatic names saved by an older build become new ones; a name the person gave stays.
- **Icons.** `WorkspaceIcon.tsx`. x= and ∫ are our own SVG drawings.
- **Tests.** `e2e/app-frame.spec.ts` (pages fill the window, menus open at their button, touch sizes), and `openTab` in `e2e/helpers.ts`, which every spec uses to open a workspace.

## 5. F2 as built

- **The clean look.** One flat surface per page; thin lines part what belongs apart, controls are quiet fills, and help lines have one size and colour. Equation, Integration, Notebook, History, Settings and the Guide have it, and so have Graphing's controls; Graphing's frame follows in F3. The tokens are in [the theme contract](theme-token-contract.md), §3a. The painted bars and chips are gone, and their tokens with them.
- **Dropdown.** `src/components/Dropdown.tsx`: a button that shows the choice, and a list at the button. It works with the arrows, Home, End, Enter, Escape and typed letters. The browser's 12 dropdowns are gone.
- **Tips.** `src/components/Tips.tsx` shows a control's `title` in the app's look, for the mouse and the keyboard, instead of the browser's tip.
- **The card at a tab.** After half a second on a tab: its name and its first three formulas (`WorkspaceTabCard.tsx`, `workspace-formulas.ts`).
- **A list inside a panel** leaves the panel open, and Escape closes one at a time (`useLightDismiss`, `nested`).
- **Settings.** The preview beside General and Math solves x³ = 2 with the settings in force.
- **History** draws its formulas from the start; before, it showed their code. A person's saved choice stays (Settings → Privacy).
- **The Guide.** Symbols: `src/lib/guide/symbol-list.ts` has each symbol's group, meaning and typed word; the keyboard page of its key is read from the keyboard itself, so it cannot go stale. Search and Symbols show "Back" when they were opened from an article.
- **Keys and mouse actions.** A key on a mouse row, or the mouse on a key row, gives the reason and the way on (`GraphControlsPanel.tsx`).
- **The page's own "New tab" buttons** in Equation and Integration are gone; "+" does it.
- **Tests.** `e2e/opens-at-its-control.spec.ts` (dropdowns, tips and the card, in five window sizes), `e2e/guide-symbols.spec.ts` (types every "You type" word in Equation), and a unit test for each new piece.

## 6. F3 as built

- **Flat inside.** Toolbar 44 px, status line 26 px, thin lines instead of cards. The lines between the list, the graph and Analyze are what is dragged; the list's handle stands on its line. At 1440 × 810 the graph has 66.6% of the window (45% before the milestone).
- **Analyze beside the graph** in every window from 600 px wide up. It is 300 to 560 px wide; the graph keeps at least 320 px where the window allows it. The graph keeps its left and right limits, and closing Analyze gives the same view back. Where the list is a drawer, opening Analyze puts the list away. Upright phones keep the panel over the graph until F4.
- **Panels at their button.** Grid & Axes, "…", Add item, Curve style, the slider's play options, the piecewise menus and Examples use the shared placing code. Curve style is tall, so where it fits neither below nor above its button it stands beside it. A panel closes when its button is scrolled out of the list. Graphing's own placing code (`useMenuBeside.ts`) is gone.
- **Complex pictures.** The bar over the picture is gone. "Complex map display" (Domain color, 2×2 components) stands in the toolbar while Complex or Both is on, and in "…" when the window is narrow. What is known about the map, and what draws it, stand in the status line.
- **Markers of Analyze** stand on the picture that their finding belongs to. Before, in Both, a marker of the Real graph was placed over the whole panel, about 219 px from its true place at 1440 px.
- **The colours of the 2×2 components** (owner, 2026-12-26: choice A). A value v takes the share |v| / (|v| + s) of the colour range, s being the median of |f| in the view, the same for Re f, Im f and |f| (`graph-complex-components.ts`; the global operator of Reinhard and others, 2002, with the median as the typical value). Before, the largest sample set the scale, so one sample near a pole dimmed the picture, and by how much changed with the window's width.
- **Complex maps are computed with the compiled function** (`sampling/complex-function.ts`), as loci were: maps, traces, trajectories and complex values share it. (z³ − 1)/(z² + 1) shows after 0.17 s instead of 6.3 s. Maps with decimals, sec, csc or cot, which stayed empty, are drawn. Analyze searches zeros and poles with the same function, so it finds them in maps with decimals too.
- **The inverse functions** (arcsin, arccos, arctan, arsinh, arcosh, artanh) are computed by Kahan's formulas (*Branch cuts for complex elementary functions*, 1987), on the processor (`evaluator/complex-inverse.ts`) and on the graphics card (`renderers/gpu/complex-program.ts`). The textbook logarithms they replace lose all digits for large |z|, from about 1,000 on the graphics card, where maps showed black speckles. Each branch cut keeps the side it had.
- **Analyze lists every zero and pole of a quotient of polynomials once** (`sampling/complex-rational.ts`), with how often it counts, and a last card with the totals. The search from 57 starting points repeated a multiple zero and missed others. The formula is written as exact factors that repeat no root and share none (Yun's square-free parts and factor refinement), so the count is a factor's power. A root without a closed form comes from Aberth's method with exact residuals, inside a disc of radius n·|p/p′| that holds no other root. Equations in z use the same factors; (z³ − z − 1)² = 0 gave an error before. Decided by the owner on 2026-12-26: other maps, such as sin(z²) or πz² − 1, keep the search, which can miss some, until a step of their own right after F3b: splitting the view into boxes until each zero that the argument principle counts is found.
- **Tests.** `e2e/graphing-frame.spec.ts` (the graph's share, Analyze's view and width, the complex switch, the markers' places), and Graphing's panels in `e2e/opens-at-its-control.spec.ts`.

## 7. F3b as built

- **Four spaces**: Studio, Day, Evening and Dark, for 3D only. In 3D the toolbar's Theme list holds them; in 2D it holds the backgrounds. A new graph opens in the space chosen last, Studio at first (`graphSpace` in the settings). A 3D graph saved before this step opens in Dark, with its view unchanged.
- **Colours** are theme tokens (`--paint-graph-space-…` in `instrument.css`). The page reads them (`graph-space-context.ts`) and hands them to the renderer.
- **Drawing** (`renderers/three/space.ts`). Two triangles over the whole picture. The sky's colour depends on the direction of sight. The ground is the plane z = 0, met by each line of sight; a line's strength in a pixel is the exact mean of the line pattern over the pixel (box filter), so far lines fade and do not flicker. Lines stand at 1, 5, 10, 50, … and come and go gradually with the zoom. Without perspective there is no horizon, and the background is one plain colour.
- **Grid switches.** Major grid, Minor grid and the type None work in 3D. The strengths Light, Medium and Strong come with item 16 of `graphing-look.md`.
- **An edge.** In Studio, Day and Evening, curves and points have a dark edge of 1.25 px, because their colours alone do not reach 3:1 on a bright sky.
- **The first view** stands 14.4° above the ground (32° before), so the horizon shows. A surface seen from its edge there, such as z = x, opens from another side; each surface of a graph is judged on its own.
- **The horizon** changed on 2026-12-27 (owner, GRAPH3D-FIX1): no light strip, and a thin line as a setting. See `graphing-look.md` §5.
- **Tests.** `e2e/graphing-spaces.spec.ts`, `renderers/three/space.test.ts` (contrast, the ground's lines), `GraphSpaces.ui.test.tsx`.

## 8. F4 as built

- **What counts as a phone**: a coarse pointer and a shorter side of at most 640 px; on its side when it is also clearly wider than high (5:4). `src/lib/device/phone-layout.ts` and `phone.css` use the same queries. Tablets keep the tabs.
- **One title bar** (`WorkspacePhoneBar.tsx`) in place of the tabs. A tap on the name lists the open tabs, each with its first formula and a close button; below them are Rename, Stop jobs and Close others. The app's mark is in ☰.
- **Menus from the bottom.** Upright, every menu, dropdown list and small panel is a sheet at the bottom with rows of 48 px (`asSheet` in `anchored-layer.ts`). The page behind is dimmed and takes no taps; it wakes just after the finger that closed the sheet has left. On its side they open at their button.
- **Settings and History**: the sections are a dropdown, the days are in Date range, and there is no bottom line.
- **Graphing upright**: the graph fills the page; the list is a sheet under it (`GraphSheetTop.tsx`, `graphing-sheets.css`) that rests at one row, half open or over the graph. While it is dragged the graph keeps its size. The sheet's top line holds the status. Analyze takes the list's place. The same layout serves any window under 600 px.
- **Graphing on its side**: its toolbar is in the title bar. The list (300 px) and Analyze (330 px) open beside the graph, one at a time; the list is closed at first, but an empty graph opens with it, ready to type.
- **Real, Complex and Both** are one list on a phone, with the complex display in it (`GraphDomainMenu.tsx`). A row has its eye and "…", which holds color and line, the options and Delete.
- **Typing.** The page ends above the maths keyboard (`keyboard-room.ts`, from MathLive's documented events), with the row and part of the graph in view. On its side the title bar gives its place away meanwhile.
- **Notch and home bar**: `viewport-fit=cover` with the safe-area insets.
- **Sizes measured** (part of the screen the graph has): 65% at 390 × 844 and 360 × 640 with the sheet half open, 79% with it low, 88% on its side with the list closed.
- **Tests.** `e2e/phone-layout.spec.ts`, `WorkspacePhoneBar.ui.test.tsx`, `GraphSheetTop.ui.test.tsx`, `keyboard-room.ui.test.tsx`, and the phone sizes of `e2e/graphing-panels.spec.ts`.

## 9. F5 as built

A tester who had not seen the work and a reviewer went over it. What they found in the frame is fixed, each with a test; what is older than this milestone is listed in the dossier.

- **The tab strip.** The open tab stays in view, with a readable name, when the window gets narrower or many tabs are open. The arrow keys, Home and End walk along the tabs. After a name is changed, the focus is back on its tab.
- **What opens.** Tab leaves a menu beside its button; in a small question it goes round its buttons. A layer closes when its button leaves the page, as when the phone is turned. Long names end in "…" and keep the buttons beside them.
- **Typing on a phone.** The row stands above the first-time tip too, on every page, and on its side every page gives the title bar's place away. The tap that opens the keyboard presses nothing else: the browser sends that tap's click to whatever stands under the finger once the page has moved.
- **The sheets.** Turning the phone while a sheet is dragged leaves it whole. What "…" opens in a row is brought into view, and a list at its lowest rest opens half. On its side the list is 300 px wide and Analyze 330, as §8 says.
- **Finger sizes** (40 px, menu rows 48) in every panel of Graphing, Notebook's toolbar, Settings and the Guide.
- **The notch.** The title bar's height includes the room above it.
- **Contrast.** The placeholders in the fields of Equation and Integration have at least 4.5:1 (1.3:1 before).
- **Analyze's rings** stand on their points; they stood 5 px too low, before this milestone too.
- **Speed.** Moving and zooming run at 60 pictures a second, as on `main`. On a processor slowed four times a picture takes 27 ms instead of 23, because the graph is a third larger; at the same size the two are equal.
- **Tests** run in Firefox too: `phone-layout`, `app-frame`, `opens-at-its-control`, `graphing-frame`, `graphing-panels`, `graphing-spaces`. Three phone tests are left out there: the test tool cannot turn a phone page, drag with a finger or imitate a notch in Firefox.

## 10. F6 to F10 as built

**F6, formulas with i and roots.** The tester found that w = (z − i)/(z + i) was refused. The cause was wider: Compute Engine's canonical form does not always keep a formula's value.

- **What changed the value**: its arithmetic with i (2(i − 2) became 2i, and 1/(2i) became −i); joining powers, so that (z³)^(1/2) became z^(3/2), which has the other sign on part of the plane; and taking numbers out of roots inside a quotient (∛(√2)/x became 1/x).
- **The fix** (`src/lib/graphing/parser/exact-form.ts`): the library sees a letter in place of each such part, and the part is put back after it. Everything else is simplified as before.
- **Measured** on 12,000 random complex formulas and 12,000 real ones, against the value of the formula as typed: before, 65 wrong, 53 refused and 1 with lost points; after, none.
- Equation and Integration are not affected: Equation reads formulas with its own reader, and Integration takes the library's raw form, which changes nothing. When Graphing's parser moves to Rust it gets a canonical form of its own.

**F7, tabs that come back.**

- **One store** (`src/app/runtime/tab-session.ts`, `tab-session-window.ts`) holds all tabs of a window in localStorage, under `rezanova.tabs.v1.<number>`. It replaces the drafts that Equation and Integration each kept; those are read once and removed after the first successful save.
- **Several windows.** Each window holds a Web Lock on its number. A window opened beside another starts empty. The first window after all were closed takes the tabs of the last one closed that has work, and the tabs with work of the others. A reloaded page, also after a crash, finds its own number.
- **Never over another's work.** A window writes only where it finds what it read or wrote itself; otherwise it goes on under a new number. This holds without the locks too (a plain http address): two open windows can then show the same tabs, but none is lost, and a tab both held stays one. A page that the browser brings back with its Back button gives way to a later page of the same window.
- **When it writes**: 400 ms after a change, when the page is hidden and when it is left. Text that Graphing had not yet taken over (it waits 240 ms) is handed over first (`pending-work.ts`), also when its tab closes.
- **After an error page, or a start that never got through** (the page did not answer five seconds after it opened), the tabs are kept and an empty one opens in front, so that a tab that stops or freezes the app cannot do it every time.
- **Settings hold in every open window** (`useAppPersistenceRuntime.ts`). Before, a second window saved its older settings over a change made in the first, which would have switched "Remember my open tabs" on again.
- **A browser that blocks what a site keeps** starts the app with one empty tab.
- **A full disk**: the oldest closed tabs are given up first, then the app says that the tabs could not be saved.
- **Answers are not stored.** While a closed tab can be brought back, it keeps its answer in memory.
- **Closing a graph asks nothing.** The question about running work now comes only where work would be lost, not while a graph is being drawn.
- **On the desktop** the switch is kept with the other settings (`src-tauri/src/lib.rs`). The chosen 3D space (F3b) was missing there, so the desktop app forgot it; fixed.
- **Tests**: `tab-session.test.ts`, `closed-tabs.test.ts`, `e2e/open-tabs.spec.ts`.

**F8, a notebook's last words.** Notebook saves 750 ms after the last key. A save first reads the stored revision and then writes, and a page that is going away gets no answers any more, so what was typed last was lost.

- **A copy in one step** (`src/lib/notebook/persistence/unsaved-copies.ts`): the page writes the unsaved notebook into a small database of its own, with one write and `commit()`. The browser finishes that without the page.
- **The next opening** saves the copy like any other change and removes it. A save that was still on its way counts as the notebook's own.
- **Another window's newer text is never replaced**: then the copy goes among the notebook's versions, where it can be restored. Of two copies the newer one is shown.
- A copy that cannot be saved stays for the next time. Deleting a notebook for good deletes its copies.

**F9, a graph that keeps up without a graphics card.** The speed test on a slowed processor failed on `main` too, and by more here, because the graph is 33% larger. Its four limits had four causes.

- **Moving** (limit 24 ms a picture, was 50 to 67). The layer that fills regions runs on the graphics card, and without one the browser imitates it on the processor. Its rule to soften a moving picture went back to full sharpness after every notch of a mouse wheel. Now `src/lib/graphing/renderers/gpu/painter.ts` measures a new picture once at rest. Where it fits into its share of a display frame, nothing changes. Where it does not, the moving picture is softer (down to 0.35), with half the pixels again if it still comes late, until the graph rests. The sharp picture is then drawn out of sight, one strip a frame, and shown when complete.
- **Work for nothing.** Each picture of a movement wrote the outlines of the regions as text, also of those that the layer draws and the SVG hides. A hidden shape is now written only when it is shown, and each corner once. This helps every computer.
- **The first picture** (limit 150 ms, was 143 to 207). Half of its waiting was the scene's checksum, which sent every single character through the text encoder. ASCII is now read directly; the checksums are the same.
- **Typing** (limit 50 ms, was 65 to 69). The app was not slow: the test typed into a row that nobody had clicked, so it also measured moving the focus there. It clicks the row first now (about 38 ms; 35 on `main`). No limit was changed.
- The pictures of complex maps, and curves in the complex plane at rest, are drawn as before.

**F10, keys that keep their symbol.** In about 1 of 30 page openings (27 of 800), a key of the on-screen maths keyboard showed and typed another key's symbol, such as 4 on the 7 key, or ∃ on the "=" key.

- **The cause** is MathLive: it names each key by a random number out of 100,000 and does not look whether the number is taken. The newest version (0.111.4) still does this, and `main` had the fault too.
- **The fix:** `numberKeyboardKeys` in `src/lib/mathlive-ext/adapter.ts` counts the keys instead. It replaces one inner function of MathLive, so a test on the real library fails if an update renames it, and also once MathLive has mended the fault itself.
- **The version stays 0.111.4** until our own editor, REZ, replaces MathLive. Only a security fix raises it. The update robot already leaves it alone and still proposes security fixes; a test now holds the pin.

## 11. Rules

- Nothing is drawn over an opened panel, and at rest no two things share a place (`e2e/graphing-panels.spec.ts`).
- Other sessions' areas change in look and place only.
- The Guide changes in the step that changes what a person sees.

## 12. After this milestone

- **Better pictures of complex maps** (scaled numbers, averaged dots) are a pull request of their own, after this one. **The complete zero search** for maps that are not quotients of polynomials comes with the Rust kernel (K4, K5); its findings are recorded with that pull request (owner, 2026-12-26).
- **A search box for the app** (owner, 2026-12-25: later, as its own step). It finds open tabs, workspaces, settings and Guide articles. Ctrl+K, which opens the "+" list today, would open it.
