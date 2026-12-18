# OFFLINE1: the phone-input probe

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## How it was measured

- **When and what:** 2026-12-18, the Vite dev server on `main` at `81b9a271`, in Chromium's Pixel 7 emulation (412 × 839, touch). The page is the Equation page, the app's first workspace.
- **The scripts** are in `raw/` (`probe1.cjs`–`probe3.cjs`). They read MathLive's parts through the field's shadow root, for measurement only. The candidate rules were injected with `addStyleTag`, and the policy was set on the field; nothing in the app was changed.
- **Not run:** WebKit iPhone emulation, because Playwright's WebKit is not installed in this cloud session. Its download hosts (`cdn.playwright.dev`, `playwright.download.prss.microsoft.com`) are blocked by the session's network policy.

## Today (`probe1.cjs`, `probe2.cjs`)

- **Room for the math:** a row's field is 195 px wide. MathLive's keyboard and menu icons are 60 × 60 px each, from its `@media (pointer: coarse)` minimum, leaving the content part 37 px.
- **The keyboard:** its typing element is a `contenteditable` span with `inputmode=none`, written into MathLive's own markup (`mathlive.mjs` line 39432). The phone's own keyboard therefore never appears, whatever the policy. With the policy `auto`, tapping the field opens MathLive's keyboard, 306 px tall (36% of the screen).
- **A long input:** an 857-px expression is shown through the 37-px content window. The content part is `overflow: hidden`, and the container is `touch-action: none`, so no swipe can scroll it.
- **A tall input:** the field grows (to 144 px for a four-level fraction).

## The candidate rules (`probe3.cjs`)

On a coarse primary pointer at most 640 px wide:

```css
math-field::part(menu-toggle) { display: none; }
math-field::part(virtual-keyboard-toggle) { min-width: 36px; min-height: 36px; width: 36px; height: 36px; margin-right: 0; }
math-field::part(content) { overflow-x: auto; overflow-y: hidden; scrollbar-width: none; }
math-field::part(container) { touch-action: pan-x pan-y; }
```

The policy was `manual`.

| Check | Result |
| --- | --- |
| The keyboard icon | 36 × 36 px; the menu icon is gone |
| The content window | 129 px (was 37) |
| Tapping the field | The cursor only; the keyboard stays closed |
| Tapping the keyboard icon | The keyboard opens; tapping it again closes it |
| A sideways swipe inside the content (CDP touch events) | `scrollLeft` 0 → 276 |

## The user's decisions from it

- **Decision 9:** MathLive's keyboard on demand, from the smaller icon. The phone's own keyboard was not chosen: it would need a change to MathLive's typing element.
