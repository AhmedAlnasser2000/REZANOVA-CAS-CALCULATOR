# GUIDE8 plan

Inline investigations · 19 December 2026 · written on branch `claude/guide8`, which starts from `claude/guide7` (pull request 141, with main merged in at `ce454548`)

Approved by the owner on 19 December 2026 ("Approve the design"), after the choices in §2 were settled in dialogs. The design's own calls (a fixed view, a picture of the parabola before it starts, no new teaching text) were approved with it.

## 1. Why

The Guide explains each graph example in words and offers Open in New Tab. A reader cannot see what an example draws without leaving the article, and the one investigation built around motion (the moving parabola) cannot be tried where it is explained. GUIDE8 lets a reader try the parabola in place and see every other 2D graph example's result in the article, without changing their own work or starting any computation just by reading.

## 2. Owner decisions (19 December 2026, dialog answers)

1. **The live example:** a small editable graph in the article: the example's rows, editable; the slider for its parameter; the graph. Not chosen: slider only; the whole Graph page.
2. **Scope, after it was clear the Guide shows no result pictures today:** the parabola ("From two crossings to one touch") becomes live; the other eight 2D graph examples get a drawn picture of their result. Not chosen: the parabola live only; all nine live. (An earlier answer, all nine live, was replaced by this one.)
3. **How the live graph is built:** a compact Guide component made from the Graph page's own parts; the Graph page is otherwise untouched (decision 5). Not chosen: the Graph page in a compact mode; a shared Graph core refactored out of the page.
4. **Still in force from earlier gates:** the investigation-style rewrites (the outside review's pilots) wait for GUIDE9; GUIDE8 adds no new teaching text beyond what its controls need.
5. **The slider's motion, decided after approval:** the Graph page's slider-motion wiring (about 55 lines: live values, the live lane, its subscription, the live picture's hand-back and saving the real view) moves unchanged into a shared hook, `useGraphPageMotion`, used by the Graph page and the live graph ("Move it to a shared hook"). Not chosen: a copy of the wiring in the Guide. This is the Graph page's one change.

## 3. What exists today

- **Rules for live examples** (`guide-plan.md`, "Safeguards for live examples"): reading an article starts no computation; the reader starts and resets an experiment; edits belong to that example; practice stays out of drafts and History; a late result never replaces a newer edit or reaches another article or tab; a readable example remains when the live control is unavailable; Open in New Tab leaves existing tabs untouched.
- **The Graph page** takes its graph from whoever mounts it and returns every change through `onUpdateSession` (`GraphWorkspacePage`, `useGraphWorkspaceController`). A parameter row draws its own slider (`GraphExpressionRow` → `GraphParameterControls`). Smooth slider motion is `useGraphLiveLane`; the graph is `GraphViewportHost`.
- **Sampling** runs in one shared worker (`graphSamplingApplicationHost`). A new request supersedes the running one, and results are matched by workspace instance and request id, so a result cannot land in another workspace.
- **Examples** open in a new tab through `launchGuideExample`, which builds a Graph session with `graphSessionWithExample`.
- **Pictures:** the Guide draws four small hand-made SVG diagrams (`GuideDiagram`). No example shows its result. The repository's rules allow SVG images only and keep screenshots out of the app.
- **The nine 2D graph examples:** points, parabola, jump, region, circle, rose, path, integrand-view, poles. The three complex maps and the 3D wave keep Open in New Tab only.

## 4. Approaches considered for the live graph

| | Approach | Trade-off |
|---|---|---|
| **A** | Compact Guide component from the Graph page's parts | Same mathematics, Graph page untouched; the Guide repeats a little wiring. **Chosen (decision 3).** |
| B | The real Graph page with a compact switch | Most reuse; the page gains a second mode and its full-window layout must fit an article. |
| C | Refactor a shared Graph core out of the page | One copy of the wiring; a sizeable Graphing refactor for one example. |

## 5. Design

### 5.1 The live parabola

- **Before:** the example card reads as today, with its picture (§5.2), Copy Input and Open in New Tab, and a new **Try it here** button. Nothing is computed.
- **Try it here** opens the live graph under the example's text:
  - the example's two rows (`a=2`, `y=x^2+ax+1`) as the Graph page's own editable rows; the parameter row shows its slider with Value, Min, Max, Step and Play, exactly as in a Graph tab;
  - the graph at the example's viewport, drawn by the Graph page's viewport;
  - **Reset** (back to the example's rows, viewport and a = 2), **Open in New Tab** (a new Graph tab with the reader's current rows and slider; existing tabs untouched), **Close** (stops and hides it).
- **What it does not offer:** + Add item, removing rows, the toolbar, Analyze, the examples gallery, the piecewise branch editor and the point-list editor. Anything beyond the two rows goes through Open in New Tab. A row the reader types into a kind that needs one of those editors (a piecewise or a point list) shows the row's own message and points to Open in New Tab; it never leaves the live graph in a broken state.
- **A fixed viewport.** The live graph does not pan or zoom, by wheel or touch, so the article keeps scrolling over it on a phone and the motion stays comparable (the article already says to keep the viewport fixed). Tap or click still traces. Panning and zooming are a Graph tab's (Open in New Tab). The Graph page itself is untouched; its viewport part gains one optional setting that holds the view fixed, off everywhere except the Guide.
- **Practice is never saved.** The live graph holds its session in memory under its own workspace instance id (`guide.live.<example id>`); `onUpdateSession` keeps it in memory only. Nothing reaches drafts, History, settings or the Graph tabs' storage.
- **Lifetime.** The reader's edits stay while the Guide tab is open, across other articles and other tabs, and return when the reader comes back to the example. Reload or closing the Guide tab clears them. Leaving the article, or Close, stops any run in progress.
- **One live example at a time.** Only the parabola is live in GUIDE8; the rule is built in so a later example cannot run beside it: starting another closes the first and keeps its edits.
- **Late results.** A result from before Reset, an edit or Close is ignored: the existing request ids and instance id do most of this, and the live graph adds a generation check of its own on Reset.

### 5.2 Pictures of the other eight examples (and the parabola before it starts)

- **What:** one drawn picture per 2D graph example (points, jump, region, circle, rose, path, integrand-view, poles, and the parabola at a = 2), showing what Graphing draws for the example's rows at its viewport, including the marks the articles refer to (the jump's open and filled endpoints, the region's dashed strict boundary, the asymptotes of tan x).
- **Made ahead of time,** so reading starts no computation: a tool runs each example through the app's own graph sampling and SVG renderer at a fixed size and stores the result as data (element names and allowed attributes; no scripts, styles or colours).
- **Shown by the Guide** from that data with React SVG elements, coloured by theme tokens (no raw HTML, no colour literals), scaled to the card's width, with a text alternative naming what the graph shows.
- **Kept current:** a check regenerates the pictures and fails when they differ from the stored data, as the graph-kernel corpus gate does. It runs where the SVG renderer can run (the unit-test environment if it works there, otherwise Chromium in the e2e job); the builder decides and records which.
- **Loaded with the article,** not at app start, so the startup bundle budget is unchanged.

### 5.3 Guide text

- Graph → A family of parabolas names Try it here, Reset and Open in New Tab for the live version.
- Welcome → Read, try and return says some examples show a picture of their result and one can be tried in place.
- The census and the source scan list the new controls; each maps to a section that names it.

### 5.4 Checks

- **Unit:** the live session builder (instance id, rows, viewport, a = 2); Reset restores it; the pictures' regeneration check; the picture renderer refuses an element or attribute outside its list.
- **Component:** Try it here shows the rows, slider and graph; Reset; Close; `onUpdateSession` never reaches storage; the picture has its text alternative.
- **Browser** (a new `e2e/guide8.spec.ts`, which the CI alignment gate then requires in CI):
  - opening the article starts no sampling request;
  - Try it here draws; moving the slider changes the curve; editing the parabola row redraws;
  - Reset restores a = 2 and the rows; Close stops it;
  - Back or another article during a run: no error, nothing drawn elsewhere;
  - switching to another tab and back keeps the edits; reload clears them;
  - Open in New Tab carries the current rows and a; other tabs are unchanged;
  - storage after practice equals storage before, apart from the Guide's reading position;
  - 360 px touch phone: the article scrolls over the live graph; the controls fit; editing a row opens the app's own phone keyboard, as in a Graph tab;
  - each picture renders and matches its example (desktop and phone captures for the owner).
- **The owner's read:** screenshots of the parabola before and during a try, and of all eight pictures, at desktop and 360 px; the owner may also try it on the iPhone.

## 6. Constraints

- The repository's rules: the file size cap and licence headers; theme tokens only; Trusted Types (no raw HTML writes); the MathLive freeze (the rows use the existing math editor; no new MathLive importers); SVG images only; stable Guide IDs; screenshots are evidence for the owner, not committed.
- Graphing behaviour is unchanged: no new sampling path; the Graph page's one change is decision 5's shared hook, moved without changing behaviour.
- Local runs: focused tests by name; never the crusher cases, Notebook's or Integration's full suites; the static gates one by one.

## 7. Not in GUIDE8

- Live Equation or Integration examples; live complex or 3D graphs; pictures of complex or 3D examples.
- New investigation text (GUIDE9).
- Saving practice, learning notes or bookmarks of edits.
- Pan and zoom inside the article.

## 8. Left to the builder

- Where the live graph's code lives (a `src/app/workspaces/guide/` component is expected) and how the Graph page's parts are composed.
- The pictures' fixed size, the stored data's format and where it lives, and whether the regeneration check runs in the unit-test environment or in Chromium.
- The live graph's height at desktop and phone widths, and focus order after Try it here (the first row is expected).
- Exact Guide sentences, checked against the built controls.
