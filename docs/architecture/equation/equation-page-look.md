# The Equation Page's Look

Date: 2026-12-03. Status: **the user's decision on the mockups made before planning W0B-1 WIRING1.** W0B-1 builds the page in this look. The mockup images were delivered in the conversation and are not stored in the repository.

## 1. Decision (user, 2026-12-03)

- **One theme in practice now: Instrument.** It is the app's own look: a dark teal shell, with the maths on sage LCD displays.
- **Ink, Paper and Aero are recorded for later** (§4), to be offered as themes in Settings once the page has settled.
  - Until then, no theme switcher and no second theme's styles are built.
  - The reason: no maintenance burden while the page is still being built.
- **One layout for every theme.** The four mockup batches had the same layout, so a theme is a set of design tokens (CSS custom properties) plus a few details.
  - W0B-1 writes its styles against tokens rather than raw colours.
  - This keeps a later theme cheap without building one now.
- **Instrument had to come alive.** The user found the first Instrument batch dull for declarations, compared with the mockups made for the input gates. The revision (§2) gives each kind of name its own colour.

## 2. Instrument, revised

**The idea:** each kind of name has one colour. The colour runs from the declaration row (a coloured keyword key, like a calculator's shift key, and a band on the LCD) to the name's chip in the Names panel.

| Kind | Colour | Where it shows |
| --- | --- | --- |
| Unknowns (Solve for) | blue `#5598ff` | Solve-for chips; "for V" on the answer |
| Parameters (`param`) | teal `#2dd4bf` | `param` key and LCD band; Parameters chips |
| Constants (`constant`) | violet `#a78bfa` | `constant` key and LCD band; the meaning slot's text; Constants chips; the double underline of a second meaning |
| Defaults (readings) | neutral, dashed | Readings chips |

**The other colours have one job each:**
- **Blue** is also the interaction colour: focus rings, the selected menu line, Real/Complex, and the fix buttons. The app's Equation page already uses this blue.
- **Amber** is the Solve key.
- **Statuses:** red for errors, amber for warnings, sky for hints, green for Verified.

**The maths itself is never coloured.** Symbols inside fields and answers keep the display's ink, so colour never competes with reading the maths.

**The tokens.** These are the mockup's values; W0B-1 may tune them on the real page.

| Token | Value |
| --- | --- |
| Shell ground | `#0c1314`, a radial sage and amber glow; workspace `rgba(20,29,31,.82)` |
| Text, muted, headings | `#dce4db`, `#9fb0a3`, `#f0f6e9` |
| LCD field (rows) | `linear-gradient(180deg, #dfe5c9, #bccbab)`, ink `#15251b`, inset shadow |
| Declaration LCD | the same with 5% of the kind colour, and a 6 px band of it on the left |
| Keyword key | the kind colour as a lit key (lighter at the top), dark ink, uppercase IBM Plex Mono |
| Answer display | the LCD, larger (`#dfe5c9` → `#b7c7a4`) |
| Solve | `linear-gradient(180deg, #dcb265, #b88f45)`, ink `#1c1406` |
| Focus | `#6ea8ff`, ring `rgba(110,168,255,.42)` |
| Kinds | unknown `#5598ff`; parameter `#2dd4bf`; constant `#a78bfa` (on the LCD `#5a2bb5`) |
| Statuses | error `#ff6b5b` (wave `#b3261e` on the LCD); warning `#f2b84b` (`#9a6a00` on the LCD); hint `#8cc8ff` (`#1d5fa8` on the LCD); ok `#a6d77c` |
| Menus | `rgba(16,25,26,.97)`, selected line `rgba(85,152,255,.2)` with a blue left edge |

**The ten screens** reviewed in both batches:
1. at rest;
2. typing with completion;
3. the log menu;
4. the meaning menu on e;
5. errors, with Solve blocked;
6. the constant row's meaning slot;
7. j beside i, with its fixes;
8. the expanded answer with its verification;
9. half-screen;
10. phone.

## 3. Phone width

Below 600 px the side panel moves under the answer.

A declaration's field stays beside its key, and a `constant` row's meaning slot takes its own line.

## 4. Later themes (recorded, not built)

| Theme | The look | Before it ships |
| --- | --- | --- |
| **Ink** | A dark code editor: near-black rows (`#091013`), light ink, sky focus and Solve (`#7dcfff`), violet keywords (`#c79bf0`), IDE-like menus. The calmest and densest. | Nothing beyond the tokens. |
| **Paper** | A textbook sheet: a cream page (`#f3eedf`) on a dark desk, serif text (KaTeX Main), equation numbers, underlined lines, proofreading marks in red ink (`#8a3b2a`), navy Solve (`#1f3a5f`). | **The user: too bright to look at.** It needs a dimmer sheet, for example a darker cream or a sepia page, and a check of its contrast. |
| **Aero** | Windows 7 glass: a blue desktop (`#0b4f9c`), frosted panels, glossy two-tone buttons, white fields with a blue glow (`#3399ff`). | **A large engineering gate** (the user's words when asking for it). Every control needs its own glossy style, and the frosted glass (`backdrop-filter`) costs rendering time, which has to be measured on the app's slowest targets. |

**Choosing a theme** is a Settings decision, taken when the themes are built. It is listed among the roadmap's "to be decided" items.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
