# GUIDE7 plan

Cross-links and acceptance · 19 December 2026 · written against `main` at `c77c4b2e` (after #139, the Guide reference and GUIDE6) on branch `claude/guide7`

Approved by the owner on 19 December 2026 ("Approve the design"), after the six choices below were settled in dialogs.

## 1. Why

The Guide (31 articles, 38 examples) was written by reading the code and checking examples against the engines. GUIDE7 proves it matches the app a reader actually uses. When the owner calls the manual complete:

- every control a reader sees is explained;
- every result an article promises is what the workspace shows;
- every path into the Guide lands on the right section.

The plan's own words: "Check coverage against the live controls and inspect worked results. A valid destination alone cannot establish complete documentation" (`guide-plan.md`, delivery order).

## 2. Owner decisions (19 December 2026, dialog answers)

| # | Question | Decision |
| --- | --- | --- |
| 1 | What counts as accepted | Machine checks, then the owner reads each chapter from screenshots and signs it off |
| 2 | New Guide links in the pages | An Explain link on each known message where the app shows it, and one Guide link in Notebook's File menu |
| 3 | App faults the checks find | Wording, labels and small layout faults are fixed in GUIDE7 with a test; anything that changes how a workspace behaves is recorded for the owner |
| 4 | How the control check is built | Both: a screen census as the main check, and a source scan as a safety net |
| 5 | Where the work goes | A new branch, `claude/guide7`, with its own pull request on the owner's word |
| 6 | Whether the checks run in CI | Yes, on every pull request, together with all Guide browser specs |

Not chosen:
- (1) machine checks alone; the owner's read alone.
- (2) message links only; no new links.
- (3) record every fault; ask about each one.
- (4) census only; source scan only; checking only the controls the Guide names.
- (5) adding GUIDE7 to the earlier pull request.
- (6) a weekly run; local only.

## 3. What exists today

- **Examples** run through the Equation, Integration and Graphing engines in `src/lib/guide/examples.test.ts`. The answer fragments they check live in a list inside that test, apart from the example data. The text the reader sees (`expected`, drawn by `GuideWorkspace`) is compared with nothing. Only some Graphing and Integration examples are opened in a browser (`e2e/guide-reference3.spec.ts`).
- **The inventory** (`src/lib/guide/coverage.ts`, 72 groups) was written from source. Nothing compares the controls a page draws with the Guide.
- **Guide links in the pages:**

  | Page | Links |
  | --- | --- |
  | Equation | 3 (the page header, Why Real?, Understand problems; and Explain in the problem list) |
  | Graphing | 2 |
  | Integration | 2 |
  | Settings | 1 |
  | History | 1 |
  | Notebook | none |

- **Messages:** 26 messages route to a section when typed into the Guide's search (`MESSAGE_LINKS`). They are drawn in about 15 files across Equation, Graphing, Integration, Notebook, History and the math editor. One is built at run time: the History notice reads "1 incompatible History record was removed." in the singular, which the route's wording ("records were removed") does not match.
- **CI** runs one Guide browser spec, `guide-page`. `guide6` and `guide-reference3` never run on pull requests.
- **Browsers here:** Chromium only. WebKit cannot be installed in the build session, so Safari's engine and a real iPhone stay the owner's.

## 4. Approaches considered for the control check

| Approach | What it sees | Cost | Verdict |
| --- | --- | --- | --- |
| A. Screen census | What the app draws in the states the test opens, including names built at run time | A list of a few hundred control names, each mapped to a section or given a reason | Main check |
| B. Source scan | Every label written in the code, including rare states and desktop-only controls | An exceptions list for labels readers never see | Safety net |
| C. Guide-named controls only | Only whether controls the Guide mentions exist | Smallest | Not chosen: an undocumented new control never fails |

**Chosen: A and B together (decision 4).**
- A fails when a drawn control is missing from the list, or a listed control is no longer drawn.
- B fails when a label in the code is neither seen by A nor listed as reachable only elsewhere (desktop app, error state) with its section and reason.

## 5. Design

### 5.1 One source for what an example shows

- Each example in the Guide's content gets the answer fragments it must show (a new field, e.g. `shows`). These are the fragments the unit test checks today, moved out of the test, plus fragments for the examples the test checks only by outcome.
- `examples.test.ts` reads them from the example data. Its separate list goes.
- A unit check requires every example to have at least one fragment.
- The reader's text (`expected`) is checked by the owner's read (5.10): the screenshots put each example's text beside the answer the workspace showed. My call: matching LaTeX fragments against English prose by machine would break on wording rather than on wrong answers.

### 5.2 Browser check: every example on screen

- For each of the 38 examples, open the article, press Open in New Tab, and run it: Solve for Equation, Integrate for Integration; a graph draws by itself.
- The workspace's shown answer must contain each `shows` fragment, read from the answer's exact LaTeX.
  - Equation: Copy LaTeX's source, or the answer card's raw math.
  - Integration: the result card.
  - Graphing: the scene's own state (item kinds, visible geometry), as `guide-reference3` already does.
- A screenshot of each shown answer is kept for the owner's read.

### 5.3 Browser check: the control census (A)

- **States opened, on desktop (1280 × 800) and on a 360 px touch phone:**
  - **Equation:** empty; a solved example; the problem list open; the Names panel.
  - **Graphing:** 2D, complex and 3D; the graph settings; the examples gallery.
  - **Integration:** empty; a result; the saved-file walkthrough.
  - **Notebook:** each ribbon tab, the File menu and each of its views, the block inspector.
  - **History:** empty, and with stored entries.
  - **Settings:** each category.
  - **The Guide itself:** Home, Search, Symbols, an article.
  - **The tab strip and its Menu.**
- **Collected:** every element with role button, link, menuitem, tab, checkbox, radio, switch, textbox, combobox, slider or spinbutton that has a name, keyed by page and name.
- **Normalised names:**
  - a state the app appends after a colon ("Line and paragraph spacing: Default") is dropped;
  - user content (a document's title, a row's math) is excluded by the scan's own rules, each with its reason.
- **The list** (`src/lib/guide/controls.ts`, my call on the file name) maps each control to the Guide section that explains it, or to a reason it needs none (for example "the field's own math"). Two failures: a drawn control not in the list, and a listed control not drawn in any state.
- **A control the census finds undocumented** gets its explanation in the Guide (a sentence in the section where a reader would look), not just a line in the list. That writing is GUIDE7's own work, not a fault to record.
- **History "with stored entries":** no workspace writes History, so the test seeds stored records the way the History tests already do (my call).

### 5.4 Source scan (B)

- Reads the labels written in the pages' code: `aria-label`, `title`, button text and the English language pack's labels.
- Every label found must be one of:
  - seen by the census;
  - listed as reachable only on desktop, in an error state or in another named state, with its section and reason;
  - in the exceptions list for labels readers never see, with its reason.
- This also covers the three inventory rows that wait on the owner's desktop-app check: their labels are checked against the Guide, though the desktop app itself is not run.

### 5.5 Browser check: every route

- Each Guide link in each page opens its article and section.
- Each message route opens its section from the Guide's search.
- Each Explain link (5.6) opens its section from where the message is shown, for every message a test can produce. Messages only the desktop app or a forced storage fault can produce are checked by a component test instead.

### 5.6 Explain links

- One shared component shows a message's Explain link. It takes the message text and looks it up in the route list, matching a message built at run time by a pattern rather than the exact text. It is placed at each of the 26 drawing sites.
- A source check fails if a routed message is drawn anywhere without it.
- The singular History notice gets a route that matches it.
- Small, text-styled, beside the message. It must not crowd a phone: checked at 360 px.

### 5.7 Notebook's Guide link

- One entry in Notebook's File menu, opening the Notebook chapter (`write`). Nothing else in Notebook's interface changes.

### 5.8 Faults the checks find (decision 3)

- **Fixed here, with a test:** a wrong or stale label, a wording fault, a small layout fault (like GUIDE6's clipped Settings choices), a Guide sentence the app contradicts.
- **Recorded:** anything that changes how a workspace behaves. It goes in `docs/architecture/guide/guide7-audit.md` and `.memory/open-questions.md`, and the Guide describes it as it is.

### 5.9 CI (decision 6)

- CI's browser job adds `guide6`, `guide-reference3` and GUIDE7's checks after `guide-page`.
- The CI alignment gate is updated with them.
- The time they add is measured on the first CI run and reported. My estimate is 6 to 9 minutes.

### 5.10 The owner's read

- For each chapter, I send screenshots of every article at desktop and phone width, with its examples' shown answers and a short checklist.
- The owner replies with what is wrong. I fix it, or record it under 5.8.
- The audit records each chapter's sign-off with its date.
- **GUIDE7 is done when** the checks pass in CI and every chapter is signed off.

## 6. Constraints

- **Repository rules:**
  - the file size cap and licence headers;
  - no colour literals; theme tokens only;
  - Trusted Types: no raw HTML writes;
  - the MathLive freeze;
  - images in SVG; screenshots are evidence sent to the owner, not committed.
- **Local runs:**
  - never run the crusher cases or Notebook's full suites; run focused tests by name;
  - the full suites run in CI;
  - Chromium only.
- **Section IDs stay stable:** an article or section may be added, never renamed.
- **Pushes and the pull request:** push after each step on `claude/guide7`; the pull request only on the owner's word.

## 7. Not in GUIDE7

- The eight defects still recorded from GUIDE6, unless a check shows one is a wording or label fault (5.8).
- GUIDE8 (live examples inside articles) and GUIDE9.
- Aero styling, the Rust port of the Guide, and translations.
- WebKit and a physical phone.

## 8. Left to the builder

- File names, the exact normalisation rules, how each state is reached in the browser, and the order of the work.
- These are recorded as rulings in the build ledger, each open to the owner's correction.
