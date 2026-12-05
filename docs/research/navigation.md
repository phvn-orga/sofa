# Generic TV-style navigation of web interfaces not designed for it

Research axis: how sofa can drive desktop streaming websites (and later other UIs) with arrows, OK and Back, with no per-site rules.

Research date: 2026-12-05. Every factual claim carries a source. Statements marked **[inference]** are reasoning from those sources, not observed facts. Statements marked **[unverified]** could not be confirmed and must be tested.

## 1. Conclusion and recommendation

The three-layer hypothesis (actionable elements, geometry, situation rules) holds as an architecture. Four parts of it need correcting before it becomes a design.

1. **The accessibility tree cannot be the only source of "what is actionable".** It is the best source of *meaning* (role, name, state, editable, modal), but it misses clickable `div`s. Chromium's own spatial navigation and Playwright's accessibility snapshot, which both face the same problem, add a pointer-affordance heuristic (`cursor: pointer`, hit-testing) on top of roles (sections 3.2, 3.8). The CDP accessibility serialization does not expose a "clickable" flag (section 4.3), and React 17+ attaches its listeners to the root container, so per-element listener detection fails on React sites anyway (section 4.3). Layer 1 should be: AX semantics, plus pointer affordance, plus visibility and hit-testing.
2. **Chromium already ships the W3C scoring natively.** `--enable-spatial-navigation` turns on a Blink implementation that uses the spec's weights, runs only after the page's own key handlers, and already includes the click-listener and `cursor: pointer` heuristics (section 3.2). It costs one command-line switch to test, so it is the baseline to beat. The recommended target is still an engine-side scorer working on a snapshot of candidates, because sofa needs control over the candidate set, situation rules, cross-process iframes, and later native apps, none of which the Blink feature offers **[inference]**.
3. **Key arbitration has to be "page first, engine second".** All five services bind keys in their players: Netflix and Disney+ map the arrows to seek and volume (section 4.2). Blink's spatial navigation only acts on an arrow key the page did not consume (section 3.2), and NVDA hands keys to the page in "focus mode" (section 3.6). sofa needs the same split: a *browse* state where the engine owns the arrows, and a *pass-through* state (text field, slider, composite widget, player) where the page owns them.
4. **Back already has a standard model: the HTML "close request".** The HTML standard defines a close request (it names a game controller's back button among the examples): exit fullscreen first, then a cancelable Escape keydown, then close watchers (dialogs, popovers, `CloseWatcher`), and only then "something else", such as going back in history (section 7). sofa's Back should follow that ladder and end with "return to the sofa home".

On delivery: driving Chromium over CDP works, with three constraints.

- The whole `Accessibility` domain is experimental.
- Since Chrome 136, remote debugging needs a non-default profile directory.
- Firefox has dropped CDP (sections 4.3, 8).

The recommended split is:

- an in-page observer running in an isolated world (focus, mutations, video state, rectangles), reporting through a CDP binding;
- CDP `Input.*` for input;
- CDP `Accessibility.*` read on demand for semantics.

Prototype first (section 9): DRM playback with CDP attached, trusted input, and a measured comparison of the candidate sets (AX only vs AX plus heuristics vs Blink's native spatial navigation) on the five target sites.

## 2. Reading guide

| Section | Question from the brief |
|---|---|
| 3 | Prior art (spec, Chromium, Android, TV browsers, screen readers, extensions, agents) |
| 4 | Is the accessibility tree a reliable base? |
| 5 | Video player handling |
| 6 | On-screen keyboard |
| 7 | Back semantics |
| 8 | Cross-engine, cross-OS, native apps |
| 9 | Risks and what to prototype first |
| 10 | Claims that could not be verified |

## 3. Prior art

### 3.1 W3C CSS Spatial Navigation Level 1

Verified:

- Latest TR is a Working Draft dated 26 November 2019, edited by an LG Electronics engineer and an invited expert. `getSpatialNavigationContainer()`, `focusableAreas()`, `spatial-navigation-contain`, `spatial-navigation-action: scroll` and `spatial-navigation-function` are marked at risk. Source: https://www.w3.org/TR/css-nav-1/
- Scoring: `distance = euclidean + displacement - alignment - sqrt(Overlap)`, where the orthogonal displacement is weighted 30 for left/right and 2 for up/down, alignment is weighted 5, and the lowest score wins. Source: https://www.w3.org/TR/css-nav-1/
- Search runs inside the nearest *spatial navigation container* (viewport, scroll containers, or elements marked `spatial-navigation-contain: contain`), climbing to ancestors only if nothing is found. If nothing is focusable in the direction, the container scrolls. Source: https://www.w3.org/TR/css-nav-1/
- Events `navbeforefocus` and `navnotarget` (both cancelable) let authors override. They are suppressed in cross-origin iframes by the `navigation-override` policy. Source: https://www.w3.org/TR/css-nav-1/
- The WICG incubation repository was archived on 23 March 2026. Its polyfill is described as "not yet complete" and roughly matching the spec. Source: https://github.com/WICG/spatial-navigation
- The npm polyfill `spatial-navigation-polyfill` is at 1.3.1, published 2019-11-29, with no release since (npm registry: https://registry.npmjs.org/spatial-navigation-polyfill).

**[inference]** The spec has been dormant since 2019. Its value for sofa is the scoring model and the container concept, not a library to depend on.

### 3.2 Chromium's native spatial navigation (the most relevant prior art)

Verified from the Chromium source (main branch, read 2026-12-05):

- The content switch `--enable-spatial-navigation` exists. Source: https://chromium.googlesource.com/chromium/src/+/main/content/public/common/content_switches.cc
- Scoring in `spatial_navigation.cc` uses the W3C weights: orthogonal weight 30 for left/right and 2 for up/down, alignment weight 5. Source: https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/core/page/spatial_navigation.cc
- With spatial navigation on, an element becomes focusable if it has JS listeners for `click`, `keydown`, `keypress`, `keyup`, `mouseover` or `mouseenter`, or if it carries a non-inherited `cursor: pointer` ("Such rects *look* clickable so they probably are"). Source: `Element::HasSpatialNavigationFocusHeuristics` and its use in `Element::SupportsFocus` in https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/core/dom/element.cc
- Arrow handling runs in the keyboard event manager's *default* handler, after the page's handlers and after `FocusgroupController`. The controller does nothing if a page handler already moved focus ("the webpage had a key-handler that already moved focus"). Sources: https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/core/input/keyboard_event_manager.cc and https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/core/page/spatial_navigation_controller.cc
- After moving focus, the controller dispatches a synthetic `mousemove` at the focused element so hover-dependent UIs react. Escape blurs the focused element. Off-screen candidates are ignored unless nothing else is in the direction, and obscured candidates are rejected (`IsUnobscured`). Source: same controller file.
- When Opera moved from Presto to Blink, users restored arrow-key link navigation with this same flag (forum report, not official): https://forums.opera.com/topic/17438/new-feature-spatial-navigation

**[inference]** This is an almost complete implementation of layers 1 and 2 for a single process. It can be tested on the real sites in minutes. Its limits for sofa:

- no situation rules;
- it changes the page's focus model (it makes `div`s focusable that the site never expected to receive focus);
- sofa cannot observe or tune the scoring;
- it is unclear how it behaves across out-of-process iframes **[unverified]**.

### 3.3 Android's FocusFinder

- Android's `FocusFinder` first prefers candidates inside the "beam" (overlapping the source on the orthogonal axis), then scores by `13 * major² + minor²`, where major is the distance along the direction. Source: https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/core/java/android/view/FocusFinder.java
- Amazon's Vega WebView enables spatial navigation by default for D-pad use, and apps opt out by calling `preventDefault` on `keydown`. Source: https://developer.amazon.com/docs/vega/0.24/develop-your-app-with-webview

**[inference]** Two scoring traditions exist: W3C/Blink (weighted linear sum) and Android (beam first, then quadratic). Both are cheap. The engine should make the scorer swappable and compare them on real pages.

### 3.4 TV built-in browsers and TV browser apps

- **LG webOS.** The Magic Remote has a pointer mode and a 5-way mode. Pressing an arrow switches to 5-way and hides the cursor, and shaking the remote switches back. LG states that "all apps MUST also support 5-way mode". Back is keycode 461: short press goes back, long press exits to home. Color keys are 403 to 406. Source: https://webostv.developer.lge.com/develop/guides/magic-remote
- **Samsung Tizen.** The 2015+ remotes include a gesture pointer, and arrow keys move focus. Samsung's FAQ says color and playback keys cannot be used in the TV web browser. Sources: https://developer.samsung.com/smarttv/design/input-methods.html and https://developer.samsung.com/smarttv/develop/faq/user-interaction.html
- **TV Bro (Android TV).** Its release notes mention a configurable cursor speed and a "direct navigation mode". Source: https://www.apkmirror.com/?p=13371925 (secondary). Reviews of Android TV browsers describe the virtual cursor as the main way to use arbitrary sites, with precise D-pad cursor moves on small links called frustrating. Low-quality sources, so **[unverified]**: https://digitalnpq.org/best-browser-for-android-tv/
- **Opera TV / Vewd.** No primary documentation of their navigation model was found **[unverified]**.

**[inference]** The TV browsers combine a pointer (Magic Remote, gesture pointer, virtual cursor) for arbitrary pages with focus navigation for content designed for TV. None of the sources documents a generic semantic layer in a TV browser. For sofa this argues for keeping the Magic Remote pointer as a first-class input (it already works on any site) and treating arrow navigation as the layer that must be good, not the only one.

### 3.5 Desktop spatial navigation (Vivaldi, old Opera)

- Vivaldi: Shift plus arrows moves between links and controls, and Enter activates. Source: https://help.vivaldi.com/desktop/shortcuts/spatial-navigation/
- Vivaldi forum reports, community-level evidence only: staff said the feature "needs a lot of work and breaks some sites" (https://forum.vivaldi.net/topic/44495/spatial-navigation-not-working/11), and a user complained that the algorithm is strictly geometric and skips links slightly off-axis (https://forum.vivaldi.net/post/333543).
- Old Opera (Presto): Shift plus arrows selected "the next link or form input in that direction", as quoted from old help pages in https://forums.opera.com/topic/17438/new-feature-spatial-navigation

### 3.6 Screen readers: generic semantic navigation

- NVDA presents web pages in *browse mode*, a flat virtual document read with the cursor keys. It switches automatically to *focus mode*, where "almost all keys are passed to the control", when focus lands on a control that needs it (edit fields, lists), and Escape returns to browse mode. Single-letter keys jump by type (h heading, b button, e edit field, f form field, d landmark, o embedded object such as a video player). Source: https://download.nvaccess.org/documentation/userGuide.html#BrowseMode

**[inference]** NVDA solves the same arbitration problem: who owns the arrow keys. Its rule (the AT owns the keys by default, controls that need them get them, Escape takes them back) maps directly onto sofa's browse and pass-through states. Its jump-by-type navigation also suggests a cheap remote feature: color keys bound to "next landmark" or "next heading row", which helps in long catalogues where geometric moves are slow.

### 3.7 Browser extensions for remotes and controllers

- **Web TV Remote (Firefox).** Arrow and Enter navigation for a USB TV remote. Supported sites are listed as Twitch and YouTube only, which means per-site work. Source: https://addons.mozilla.org/en-US/firefox/addon/web-tv-remote
- **Netflix Controller (FThompson).** Netflix-only, built from per-page handlers (billboard, title panel, top-10 slider). Its changelog stops at 1.0.5 (October 2020). The TODO list records that player controls don't show in fullscreen, slider timing relies on static timeouts, search breaks if the keyboard closes early, and only some panel types are supported. Source: https://github.com/FThompson/NetflixController
- **Gamepad Navigator (Fluid Project, started at GSoC 2020).**
  - Controls: bumpers move to the previous and next focusable element; the D-pad sends arrow keys to the page; Escape is mapped to a button.
  - Text and lists: clicking a text field opens an on-screen keyboard, and select lists open a gamepad-friendly dialog.
  - Its own stated limits: it "works best on pages that can be fully operated with a keyboard", and complex JavaScript controls may fail.
  - Sources: https://github.com/fluid-lab/gamepad-navigator and https://floeproject.org/news/2024-02-19-gamepad-navigator/
- **Remapad (Firefox).** A virtual cursor on the stick plus per-site mapping profiles. Source: https://addons.mozilla.org/en-US/firefox/addon/remapad/
- **Netflix Navigator (Chrome)** exists (https://chrome.google.com/webstore/detail/netflix-navigator/baifcdmbdpacahdlfeamhgijijeflmlh), but no design notes were found **[unverified]**.

**[inference]** The extensions fall into three groups: per-site handlers, which break and stall (Netflix Controller); tab-order plus arrow pass-through (Gamepad Navigator); and virtual cursors (Remapad). None does generic spatial navigation with situation rules. The Netflix Controller history is the concrete case against per-site rules.

### 3.8 Browser automation and AI agents: the same "what is actionable" problem

- Playwright's accessibility snapshot runs **in the page**, not through the CDP `Accessibility` domain:
  - It computes ARIA roles and names with its own `roleUtils` and walks into shadow roots.
  - It records whether each element is visible and `receivesPointerEvents` (hit-testing), and flags `cursor: pointer`.
  - Source: https://github.com/microsoft/playwright/blob/main/packages/injected/src/ariaSnapshot.ts
- Playwright's `getByRole` follows the W3C role and accessible-name specs. Source: https://playwright.dev/docs/locators

**[inference]** Playwright converged on the same mix as Blink's spatial navigation: roles plus pointer affordance plus hit-testing. Its in-page implementation also works across engines (Chromium, Firefox, WebKit), which matters for section 8.

### 3.9 Academic and industry literature

- No peer-reviewed evaluation of spatial navigation heuristics on arbitrary web pages was found **[unverified: absence of evidence]**.
- Microsoft holds a patent on "Directional focus navigation" that names TV-remote navigation of websites as a use case: https://patents.google.com/patent/US7735016B2

## 4. Is the accessibility tree a reliable base on the target sites?

### 4.1 Legal pressure

- **European Accessibility Act** (Directive (EU) 2019/882):
  - Art. 2(2)(b): it applies to "services providing access to audiovisual media services" provided to consumers after 28 June 2025.
  - Art. 3(6): these are services "used to identify, select, receive information on, and view audiovisual media services", including EPGs.
  - Annex I requires EPGs that are "perceivable, operable, understandable and robust".
  - Art. 32: a transitional period runs to 28 June 2030 for services using products already in use.
  - Source: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32019L0882
- **US CVAA rules** (47 CFR 79.107 and 79.108) target digital apparatus and navigation devices. A Federal Register summary says they reach the players of apps like Netflix when the app is pre-installed by the device manufacturer. Sources: https://www.ecfr.gov/current/title-47/chapter-I/subchapter-C/part-79/subpart-B/section-79.107 and https://www.govinfo.gov/link/fr/78/77249. **[inference]** A website used in a desktop browser is probably outside the CVAA rules.
- **Netflix.** A 2016 settlement with disability-rights advocates committed Netflix to make its website and mobile apps accessible to screen-reader users. Source: https://dralegal.org/case/netflix-settlement/

### 4.2 What the services say about their web UIs

| Service | Keyboard and screen-reader statement | Player keys | Source |
|---|---|---|---|
| Netflix | "You can navigate Netflix with many common screen readers" | Enter/Space play-pause, F fullscreen, Esc exit fullscreen, Left/Right ±10 s, Up/Down volume, M mute, S skip intro | https://help.netflix.com/en/node/116022, https://help.netflix.com/en/node/24855 |
| Disney+ | Keyboard navigation "with or without the use of a screen reader": Tab/Shift+Tab, Enter, arrows to scroll, Space for next section | Space, Left/Right ±10 s, Up/Down volume, F, Esc, M, S skip intro or recap | https://help.disneyplus.com/en-GB/article/disneyplus-en-fr-accessibility |
| HBO Max | Regional pages list NVDA/JAWS support and Tab or arrows. Shortcut lists disagree between regions | One page: Esc closes menus and overlays, Space/P pause, A audio menu | https://help.hbomax.com/gb-en/answer/detail/000002553 |
| Crunchyroll | "Screen readers like NVDA and JAWS can now read the buttons and menus" | Shortcut list incl. 5/10 s skips and frame stepping | https://help.crunchyroll.com/hc/en-us/articles/38490084665108-Accessibility-Features-on-Crunchyroll |
| YouTube | Screen-reader help page. Dated reports say the skip-ad button was hard to reach | `?` lists shortcuts | https://support.google.com/youtube/answer/189278, https://www.afb.org/aw/20/4/16406 |

- One Disney+ Canada page self-declares WCAG 2 AA, for that page only: https://help.disneyplus.com/article/disneyplus-en-ca-accessibility-feedback
- No independent audit of these web UIs was found. The Neil Squire audit of streaming services puts web and mobile apps out of scope: https://www.neilsquire.ca/wp-content/uploads/2026/03/Streaming-Media-Device-Accessibility-Audit-v2.pdf

**[inference]**

- All five are pushed by law or settlement to expose usable semantics, so the AX tree should name and type most controls (buttons, links, sliders, dialogs).
- "Usable with a screen reader" means usable *linearly* (Tab order, headings). It says nothing about whether element rectangles produce sensible geometric moves.
- The player shortcuts show that every player consumes arrows and Escape. That is why the page-first arbitration is required.

### 4.3 Reading the tree over CDP: capabilities and limits

Verified from the protocol definition (https://github.com/ChromeDevTools/devtools-protocol/blob/master/pdl/domains/Accessibility.pdl):

- The whole domain is `experimental`.
- Commands: `enable`, `disable`, `getFullAXTree(depth, frameId)`, `getPartialAXTree`, `getRootAXNode`, `getAXNodeAndAncestors`, `getChildAXNodes`, `queryAXTree(role, accessibleName)`. `queryAXTree` returns matches including ignored nodes.
- Events: `loadComplete`, and `nodesUpdated`, which is sent only for *previously requested* nodes.
- `enable` "turns on accessibility for the page, which can impact performance until accessibility is disabled".
- Properties exposed include `focusable`, `focused`, `editable`, `hidden`, `modal`, `hasPopup`, `expanded`, `pressed`, `selected`, `valuemin`/`valuemax`/`valuetext`, `autocomplete`, `live`, `controls`, `owns`, and `actions` (from `aria-actions`). **There is no "clickable" property.**

Verified from the Chromium source:

- `nodesUpdated` is throttled to once per 250 ms. Source: https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/modules/accessibility/inspector_accessibility_agent.cc
- Blink *includes* a generic element in the AX tree when it has a click listener (`AXNodeObject::IsClickable`), but the CDP serializer only emits the `focusable` state, so a client cannot tell "clickable div" from any other included generic node. Sources: https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/modules/accessibility/ax_node_object.cc and https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/modules/accessibility/inspector_type_builder_helper.cc
- Blink builds the AX tree over the flat tree (`LayoutTreeBuilderTraversal`, used throughout `ax_node_object.cc`), so shadow DOM content is present in the AX tree. DOM-level queries need explicit piercing. Same source file.
- Chromium keeps full accessibility support off until an assistive technology is detected. `--force-renderer-accessibility` forces it on. Sources: https://www.chromium.org/developers/design-documents/accessibility and https://chromium.googlesource.com/chromium/src/+/HEAD/docs/accessibility/overview.md
- React 17+ attaches event handlers "to the root DOM container into which your React tree is rendered", not to each element. Source: https://legacy.reactjs.org/blog/2020/08/10/react-v17-rc.html

Performance:

- The Chrome team added `queryAXTree` because the CDP backend was much faster than walking the DOM in JavaScript, with the gap growing with page size. No figures are given in the text. Source: https://developer.chrome.com/blog/puppetaria
- No benchmark of `getFullAXTree` on large pages was found **[unverified]**.

**[inference]**

- Click listeners are invisible on React sites (delegated to the root), and the CDP tree has no clickable flag. So a tile built as a `div` with an `onClick` and no role or `tabindex` exists for neither the AX layer nor a listener scan. The `cursor: pointer` and hit-testing heuristic used by Blink and Playwright is what catches it.
- The AX tree remains the best source for role, name, states, editable, modal and slider values.
- Iframes: `getFullAXTree` takes a `frameId`, but cross-origin iframes run out of process and need their own CDP target session (`Target.setAutoAttach`) **[unverified in practice]**.
- Canvas-rendered UIs expose nothing unless the app provides its own semantics.

### 4.4 Verdict on layer 1

Use a *navigation snapshot* built in the page (isolated world, section 5.1): every visible element that hit-tests as on top, and is either semantically interactive (native control, interactive ARIA role, `tabindex >= 0`, `contenteditable`) or a pointer-affordance root (non-inherited `cursor: pointer`). Attach AX role, name and states to it on demand through CDP. Measure recall and precision against hand-labelled screens before trusting either source (section 9).

## 5. Video player, handled generically

### 5.1 Observation channel

Verified:

- `Page.addScriptToEvaluateOnNewDocument` accepts a `worldName` that creates an isolated world for the script, and `runImmediately` for existing documents. Source: https://github.com/ChromeDevTools/devtools-protocol/blob/master/pdl/domains/Page.pdl
- `Runtime.addBinding(name, executionContextName)` exposes a function to the named world, including worlds created later. Source: https://github.com/ChromeDevTools/devtools-protocol/blob/master/pdl/js_protocol.pdl

**[inference]** An isolated world shares the DOM with the page but not its JavaScript globals. It can run `MutationObserver`, `IntersectionObserver` and `focusin`/`fullscreenchange` listeners, and report through the binding without being visible to page scripts. This is a better change feed than `Accessibility.nodesUpdated`, which is throttled and limited to nodes already requested.

### 5.2 Detecting the active video and its state

- **[inference]** Pick the visible `<video>` with the largest on-screen area that is playing (not paused, current time advancing), or `document.fullscreenElement` or its descendant. All of this is readable from the isolated world through standard DOM APIs.
- Media Session gives a DOM-independent channel:
  - The spec defines actions including `play`, `pause`, `seekbackward`, `seekforward`, `seekto`, `previoustrack`, `nexttrack`, `stop` and `skipad` ("skip the advertisement that is currently playing"), and is designed to bind hardware and remote-control media keys. Source: https://w3c.github.io/mediasession/
  - Chromium bridges Media Session to the OS media controls: MPRIS over D-Bus on Linux, and a Windows implementation. Sources: https://chromium.googlesource.com/chromium/src/+/main/components/system_media_controls/linux/README.md and https://chromium.googlesource.com/chromium/src/+/main/components/system_media_controls/
  - **[inference]** sofa could send play, pause, seek and next through MPRIS on Linux, or the Windows media controls, without touching the DOM. That only works for sites that register handlers, which needs measuring **[unverified per site]**.

### 5.3 Controls that auto-hide

- Blink's own spatial navigation synthesizes a `mousemove` at the newly focused element so hover-driven UIs react (section 3.2). This confirms hover-revealed controls are a known class of problem.
- **[inference]** sofa can reveal player controls by dispatching `Input.dispatchMouseEvent` (`mouseMoved`) over the video, then snapshot the controls that became visible. When focus leaves the controls, it stops moving the synthetic mouse so the site hides them again.

### 5.4 Who owns the arrows during playback

Netflix and Disney+ bind Left/Right to ±10 s and Up/Down to volume (section 4.2). There are two generic options; the spike tests both and settles it:

- **A. Page owns the arrows while the video plays and controls are hidden.** Left/Right seek through the site's own handlers. OK or Down reveals the controls and switches to engine navigation among them. This is closest to how TV apps behave.
- **B. Engine owns the arrows.** Any arrow reveals the controls and moves among them, and seeking happens through the progress slider (role `slider`, `valuetext` from AX).

In both cases the arbitration has the same shape: forward the key to the page, then act only if the page did not consume it. That is the Blink rule (section 3.2) **[inference]**. The isolated world can register a `keydown` listener on `window` at the bubble phase and report `defaultPrevented` and focus changes **[inference; ordering against page listeners registered later must be tested]**.

### 5.5 Newly appearing overlay buttons ("Skip intro", "Next episode")

Situation rule **[inference]**: while a video plays, a newly visible element that is actionable (role button or link, or a pointer-affordance root), sits within or over the video rectangle, and is not `aria-hidden` gets *soft focus*. That means a visible highlight: OK activates it, and any arrow dismisses the highlight and resumes normal handling.

Detection: `MutationObserver` for insertion and attribute changes, plus `IntersectionObserver` or a rectangle check for visibility. Do not use site shortcuts such as Netflix's S (that is a site rule).

Risks: ads and promos that look like controls; "Are you still watching?" prompts, which should come out as dialogs (role `dialog`, `modal`). Userscripts show that the Netflix skip button is a `button` with a stable `data-uia` attribute (https://greasyfork.org/de/scripts/440718-netflix-intro-skip/code), which suggests it is a real button and should be detected generically **[unverified on the live site]**.

### 5.6 Seeking

**[inference]** Prefer the site's own handlers (arrow keys forwarded, or the progress slider driven with the arrow keys once focused) over writing `video.currentTime`. DRM and MSE players keep their own buffering state, and writing the property under them may desynchronize their UI. This needs testing.

## 6. On-screen keyboard

### 6.1 Detecting an editable focus

- AX exposes `editable`, `focused`, `autocomplete`, `multiline` and `readonly`, plus the roles `textbox`, `searchbox` and `combobox` (Accessibility.pdl, section 4.3).
- `inputmode` values (`text`, `numeric`, `decimal`, `tel`, `search`, `email`, `url`, `none`) tell a virtual keyboard which layout to show. `none` means the page provides its own keyboard. Source: https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/inputmode
- **[inference]** Trigger the keyboard on `focusin` of an editable element, reported by the isolated world. Pick the layout from `type`, `inputmode` and `enterkeyhint`, and do not open the keyboard when `inputmode="none"`. While the keyboard is open, the arrows belong to the keyboard (pass-through state in NVDA terms).

### 6.2 Injecting text

- `Input.insertText` (experimental) "emulates inserting text that doesn't come from a key press, for example an emoji keyboard or an IME". `Input.imeSetComposition` handles compositions. `Input.dispatchKeyEvent` sends `keyDown`/`keyUp`/`rawKeyDown`/`char` events with `key`, `code` and virtual key codes. Source: https://github.com/ChromeDevTools/devtools-protocol/blob/master/pdl/domains/Input.pdl
- Playwright's guidance: `fill()` "triggers an `input` event with the entered text" and suits most cases. Character-by-character typing with key events is needed only when "there is special keyboard handling on the page". Source: https://playwright.dev/docs/input
- **[inference]** Use `insertText` per character by default, so search-as-you-type sites update live. Send real key events for Backspace, Enter and arrow keys. If a field shows no reaction to `insertText` (no value change, no DOM mutation), fall back to key events for that field. That is a situation rule, not a site rule.

### 6.3 Design references

- Android TV ships Gboard, which picks its layout from the declared input type, includes speech-to-text, and can be placed left, centre or right. Source: https://developer.android.com/training/tv/get-started/onscreen-keyboard
- Apple's tvOS guidance says keyboard input is hard without a hardware keyboard and recommends designing to avoid text entry. Source: https://developer.apple.com/library/archive/documentation/General/Conceptual/AppleTV_PG/CreatingaGreatTextInputExperience.html
- Steam Big Picture's "Daisywheel" keyboard drew complaints that it was slow and took the whole screen, and users asked for the Steam Deck QWERTY keyboard with predictions instead (community sources): https://steamcommunity.com/groups/SteamClientBeta/discussions/3/3185738755279036096 and https://steamcommunity.com/app/353370/discussions/0/618456760272668935
- **[inference]** A QWERTY or alphabetical grid, keeping the page visible (search results update behind it), with voice input as a later option.

## 7. Back semantics

Verified, from the HTML standard (https://html.spec.whatwg.org/multipage/interaction.html#close-requests-and-close-watchers). A *close request* is device-specific. The examples are Esc on desktop, the Android back button, an assistive-technology dismiss gesture, and "a game controller's canonical 'back' button". Its steps:

1. If a fullscreen element exists, fully exit fullscreen and stop.
2. Fire the relevant event (Esc `keydown`). If it is canceled, stop.
3. Process close watchers (`<dialog>`, popovers, `CloseWatcher`). If something closed, stop.
4. Otherwise the user agent "may instead interpret this interaction as some other action". For a back button, the spec's example is traversing history by −1.

Also verified:

- `CloseWatcher` and close requests for `<dialog>` and popover shipped in Chromium 119. Source: https://groups.google.com/a/chromium.org/g/blink-dev/c/jM5au7yYzHM
- Blink's Escape default handler calls into the close-watcher stack after spatial navigation. Source: keyboard_event_manager.cc (section 3.2).
- LG's convention: Back short press goes to the previous screen, long press exits to the home screen. Source: https://webostv.developer.lge.com/develop/guides/magic-remote

Recommended ladder for sofa's Back **[inference]**:

1. If sofa's own overlay (keyboard, menu) is open, close it.
2. If the document is in element fullscreen, exit fullscreen.
3. Send Escape `keydown`/`keyUp` through CDP, then watch for a change (dialog closed, focus moved, overlay mutation, fullscreen exited).
4. If nothing changed and the tab has history inside the app (`Page.getNavigationHistory`, same site), go back.
5. If at the app's root, return to the sofa home.

The Home button, and a long press on Back, always return to the sofa home.

**[unverified]**:

- Whether a CDP-dispatched Escape triggers Chrome's browser-level fullscreen exit, which Chrome handles outside the renderer. Fallback: call `document.exitFullscreen()` from the isolated world.
- Whether sites react to a synthetic Escape the way they react to a physical one.

## 8. Cross-engine, cross-OS and native apps

### 8.1 Engines

- Firefox deprecated its experimental CDP support in 129 and removed it in 141. Mozilla points tool authors to WebDriver BiDi. Sources: https://fxdx.dev/?p=482 and https://www.selenium.dev/blog/2025/remove-cdp-firefox/
- Since Chrome 136, `--remote-debugging-port` is ignored on the default profile directory and requires `--user-data-dir` pointing elsewhere. Source: https://developer.chrome.com/blog/remote-debugging-port
- **[inference]** CDP covers Chrome, Edge and Chromium on Windows and Linux. Keeping the observation logic in an in-page script (like Playwright, section 3.8) keeps most of the engine portable. Only the transport (CDP vs WebDriver BiDi) and AX access would change.

### 8.2 DRM and resolution (summary, the DRM axis is researched separately)

- Netflix's supported-browsers page lists Linux (Chrome, Firefox, Edge, Opera) at 1080p maximum, with Linux "not guaranteed" and unsupported. On Windows, Edge and Chrome reach 4K "with conditions", and Firefox and Opera 1080p. On macOS, Chrome reaches 1080p. Source: https://help.netflix.com/en/node/23742
- HBO Max blocked Linux browsers in 2020 by refusing Widevine licences (reported, dated): https://tech.slashdot.org/story/20/08/26/1923213/. Its current status was not found **[unverified]**.
- **[inference]** Navigation does not depend on the DRM level, but the browser choice per OS does (Edge on Windows for PlayReady). Every navigation feature must therefore work on any Chromium build, not only Chrome.

### 8.3 Native apps through OS accessibility APIs

- Chromium enables native UI Automation by default on Windows from Chrome 138. Source: https://developer.chrome.com/blog/windows-uia-support-update
- Under Wayland, clients cannot provide screen-global coordinates, so AT-SPI extents are window-relative or wrong depending on the toolkit, and Orca's synthesized clicks regressed. Sources: https://gitlab.gnome.org/GNOME/at-spi2-core/-/issues/158, https://gitlab.gnome.org/GNOME/mutter/-/issues/2074 and https://gitlab.gnome.org/GNOME/gtk/-/issues/5896

**[inference]**

- The layered model transfers to native apps: UIA and AT-SPI give roles, names and states.
- Layer 2 (geometry) depends on coordinates that Wayland does not give out reliably. On Linux, native-app navigation would need compositor cooperation or a sofa-owned compositor or session.
- Games expose no accessibility tree at all.
- Design consequence: the scorer and situation rules should consume an engine-neutral snapshot (rectangle, role, name, states, actions), with a web backend now and UIA or AT-SPI backends later.

## 9. Risks and what to prototype first

Main risks:

1. **DRM with automation attached** **[unverified]**: playback on Netflix and Disney+ with CDP attached and a dedicated profile, in Chrome and Edge, at the expected resolution.
2. **Trusted input** **[unverified]**: whether CDP `Input.*` events count as user activation (`isTrusted`, `navigator.userActivation`) for play-with-sound and fullscreen.
3. **Candidate recall** on React and `div`-built catalogues (section 4.3): misses mean unreachable tiles; false positives mean focus stops on decorative wrappers.
4. **Geometry on virtualized carousels**: off-screen tiles are often not in the DOM until scrolled. Spatial navigation must trigger the site's own scrolling (the arrow sent to the page, or its next button) **[inference]**.
5. **Key ownership errors**: stealing arrows from a slider or grid, or failing to take them back from a player.
6. **Experimental CDP domains** (`Accessibility`, `Input.insertText`) can change between Chromium versions.
7. **Latency**: snapshot plus scoring must fit the remote's key-repeat rate. **[inference]** Target under 50 ms per move, which needs measuring.
8. **Out-of-process iframes and canvas UIs**: navigation must cross frame targets, and canvas UIs are a "not handled yet" situation.

Prototype order:

1. **DRM and input smoke test**, half a day:
   - Launch Chrome and Edge with a dedicated `--user-data-dir` and remote debugging.
   - Play a title on each service.
   - Log `isTrusted` and `navigator.userActivation.isActive` on CDP-dispatched clicks and keys.
   - Try Escape against fullscreen.
2. **Baseline with zero code**: run Chrome with `--enable-spatial-navigation` and drive the five sites with arrows, OK and Escape sent over CDP. Record where it fails. This calibrates how much the engine must add.
3. **Candidate-set study**: on fixed screens of each site (home, title page, search, player), dump the AX-only candidates, the AX plus pointer-affordance candidates, and Blink's spatial-navigation-focusable set. Score them against hand-labelled actionable elements.
4. **Engine scorer on the snapshot**: W3C weights and Android's beam scoring side by side, with page-first arbitration.
5. **Player situations**: active-video detection, control reveal, overlay soft focus (skip intro, next episode), arrow-ownership options A and B, and a Media Session/MPRIS check per site.
6. **Keyboard**: `insertText` into each site's search field, with the key-event fallback.
7. **Back ladder** on each site: dialogs, title panels, player, fullscreen, app root.

## 10. Claims not verified

- Behaviour of Chromium's native spatial navigation across out-of-process iframes.
- Whether CDP input events grant user activation and trigger browser-level fullscreen exit on Escape.
- DRM playback with CDP attached; current HBO Max and Disney+ status on Linux.
- Which of the five sites register Media Session handlers (including `skipad`).
- Real AX-tree quality on each site (no independent audit found). The service statements are self-declared.
- How TV built-in browsers (Opera TV/Vewd, Samsung, LG) select focus targets on arbitrary pages: no primary documentation found.
- Performance of `getFullAXTree` on large catalogue pages.
- Peer-reviewed evaluations of spatial navigation heuristics: none found.
