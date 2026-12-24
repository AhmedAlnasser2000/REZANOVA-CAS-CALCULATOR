# GUIDE-LINKS1: the workspaces without Guide links

Date: 2026-12-24. Status: **approved by the owner and built on 2026-12-24; its pull request opens on the owner's word.** The last small gate before W3 ([roadmap](../equation/equation-phase2-roadmap.md)).

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## Why

The Guide gates (GUIDE-REFERENCE1 to 3, GUIDE6, GUIDE7) drew links into the Guide inside every workspace. The owner wants the workspaces back without them: "remove all links guide made but not the guide content itself" (2026-12-23).

## What goes

| Where | Links |
| --- | --- |
| Equation | Guide, Understand problems, Explain in Problems, Why Real?, Choose a name, and Explain beside "Verification failed" (twice) and "Solved, but too large to show" |
| Graphing | Guide, Graph help, and Explain beside four messages |
| Integration | Guide, and Explain beside four messages |
| Notebook | the Guide entry in the File view, and Explain beside five messages |
| History | Guide |
| Settings | the whole "Need help?" card, with Open in Guide |
| The app | Explain beside a notice and beside "Editor crashed." |

That is 28 links and the Notebook entry. The messages themselves stay, word for word.

## What stays

- **The Guide:** its articles, search, symbols, bookmarks and pictures.
- **The way in:** Open Guide Page in the Menu, the only one.
- **Inside the articles:** Copy Input, Open in New Tab and Try it here.
- **Help for messages:** the Guide's search finds every message that had an Explain link and opens its section. A unit test and a browser test hold this. The Guide's chapter on itself now says so: "To find out what a message means, type it into the Guide's search."
- **The page strips** above Graphing and Notebook stay out. Graphing's logo and name are in its status bar, and Notebook shows its title four times without the strip.

## The owner's decisions (2026-12-24, by dialog, with now-and-after pictures)

- Notebook's File entry: "Remove it too (Recommended)".
- The strips: "Leave them out (Recommended)".
- In the articles: "Keep all three (Recommended)".
- The Settings card: "Remove the card". Not chosen: a new text that says where the Guide is (recommended); the old text.

## How

Everything that only served the links is deleted, not hidden: `GuideLink`, `GuideExplain`, their context in `AppMain`, the message routing (`message-route.ts`), the map of Settings sections, and their styles. The list of messages the Guide explains stays, because the search test needs it.

Two tasks, one pull request:

1. [x] **The workspaces.** The links, the card, the entry and the code behind them. Each page's own tests, and pictures at 1280 and 390 pixels.
2. [x] **The Guide and the checks.** The article "Read, try and return" and two sentences elsewhere no longer describe the links. The control list loses their entries, so the census fails if one comes back. The browser tests of the links go; the search test stays.

## Tests

- The control census on a desktop window and on a 360 px touch phone: no page draws a control that is not listed.
- The Guide's search opens the right section for every listed message.
- A listed message still exists in the app's source, so the Guide does not explain messages that are gone.
- The page tests of Equation, Graphing, Integration, History, Settings and Notebook that this change touches. Notebook's and Integration's full suites run in CI.
