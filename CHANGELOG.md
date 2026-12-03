# Changelog

- Start a retained Cupertino design layer with inherited theme data, `CupertinoApp`, `CupertinoPageScaffold`, `CupertinoNavigationBar`, controlled `CupertinoTabBar` and `CupertinoTabScaffold`, edge-to-edge/notched `CupertinoListTile`, edge-to-edge/inset-grouped `CupertinoListSection`, regular/filled `CupertinoButton`, `CupertinoSwitch`, range `CupertinoSlider`, `CupertinoActivityIndicator`, tap/sliding `CupertinoSegmentedControl` variants, and basic `CupertinoTextField` widgets.

## Unreleased — 0.1.0 development

- Add focus, keyboard activation and tooltip-derived accessible names to Material
  floating action buttons, preserving content-based extended sizing.

- Follow inherited text direction for Material dialog action order and trailing
  alignment, including direction changes while the dialog is mounted.

- Wrap Material alert-dialog actions into additional rows when they do not fit
  horizontally, retaining trailing alignment when space permits.

- Use Material headline and title typography for alert dialog and app-bar titles,
  keeping their line height consistent with their font size.

- Size Material and Cupertino alert dialogs to their content instead of
  expanding them to the available height.

- Keep taps on blank Material dialog and Cupertino popup surfaces from
  dismissing their backdrops while allowing panel actions to receive input.

- Keep taps on blank modal bottom-sheet surface from reaching its dismissible
  backdrop while preserving interaction with sheet contents.

- Size modal bottom sheets to their content up to their height limit, and make
  the Material showcase scrollable on compact screens.

- Preserve child constraints and baseline queries through tooltip wrappers.

- Add focus traversal, keyboard activation and focus feedback to Material icon
  buttons while retaining arbitrary icon widgets and accessibility metadata.
- Make tooltip hover layers transparent to the framework gesture hit test.

- Draw a visible focus outline on enabled arena-backed buttons, including styled
  Material buttons and other controls that use `GestureButton`.

- Respect `FocusNode::can_request_focus` when arena-backed buttons are activated
  by pointer or accessibility input, without suppressing their callbacks.

- Clip Material button and chip content when a parent constrains it below its
  measured size, and remove the clip again when sufficient space returns.

- Apply inherited and platform text scaling to Material button labels and size
  buttons to fit their text when parent constraints permit.

- Render Material text buttons with a transparent background instead of the
  backend default button fill.

- Expose toggle state only for explicitly selected Material icon buttons and use
  their tooltip as an accessible name when no label is provided.

- Expose a native widget host that shares its gesture binding with application
  controls, and use it in the examples and newly generated projects.
- Place generated Android NativeActivity entry points in the application library
  so Android builds can include them.
- Make Cupertino tab bars lay out in vertically unbounded parents and use the
  inherited Cupertino text color when no Material theme or explicit color applies.
- Demonstrate synchronized regular and sliding Cupertino segmented controls.

- Defer Material chip text measurement until layout so chip trees can mount
  during Android lifecycle events before the first rendering pass.
- Make removable Material chips wrap their content and place their independent
  delete action at the trailing edge in both left-to-right and right-to-left layouts.
- Expose plain `Chip` labels to accessibility services and allow applications to
  customize the delete action's accessible name on `Chip` and `InputChip`.
- Apply inherited and platform text scaling to Material chip labels and expand
  chip geometry to accommodate larger text when constraints allow.
- Make Material and Cupertino sliders follow inherited text direction for their
  track, pointer values and horizontal keyboard arrows.
- Keep slider painting, snapping and accessibility actions finite across valid
  extreme `f32` ranges by calculating range geometry and steps in `f64`.
- Connect Material and Cupertino sliders to focus nodes and scopes, focus them
  after pointer interaction, and skip disabled sliders during traversal.
- Supply current placed bounds to render objects before gesture dispatch, so
  slider interactions survive rebuilds and follow first-frame or moved geometry;
  ignore accessibility actions on offstage sliders.
- Use current input geometry for Cupertino sliding segmented controls, preserve
  drag selection across owner rebuilds, and ignore offstage accessibility clicks.
- Follow inherited text direction in both Cupertino segmented controls and expose
  selected and disabled radio semantics for the non-sliding variant.
- Add keyboard focus, visual focus feedback, and directional arrow/activation
  keys to Cupertino sliding segmented controls, skipping disabled options.
- Integrate Cupertino sliding segments with retained focus nodes and scopes,
  including enabled-option traversal and cleanup after removal.
- Preserve sliding segment focus and accessibility identity by option value
  across reordering, including pointer focus deferred to the next frame.
- Retain focus-scope registrations when sliding options reorder or direction
  changes, avoiding spurious focus-loss notifications.
- Apply inherited and platform text scaling to Cupertino sliding segments and
  size their layout for the largest label when constraints permit.
- Apply the same text scaling and equal-width measured sizing to regular
  Cupertino segmented controls.
- Clip constrained Cupertino segment labels to their own options and avoid
  inverted sliding thumb or focus geometry at very small sizes.

- Add an initial Material theme foundation with core semantic `ColorScheme`
  roles, inherited `ThemeData`, an egui global-style adapter, and retained
  filled/outlined/text buttons, `AppBar`, an expanding-body `Scaffold`, and a
  controlled `NavigationBar`, themed `TextField`, owner-controlled `Checkbox`
  with optional tristate cycling, controlled `Switch`, and generic controlled
  `Radio<T>`, plus continuous/discrete controlled `Slider`. Navigation icons
  still use text glyphs; switch transitions do not animate yet, and complete
  control semantics remain open.

- Add `run_widget` desktop and Android entry points that mount one retained
  `ElementTree` across frames, and a theme-providing `MaterialApp` root. Route
  management and other Flutter `MaterialApp` services remain incomplete.

- Generate new CLI projects with a retained `MaterialApp` root, themed
  `Scaffold`, controller-backed stateful counter and the shared desktop/Android
  widget host.

- Add a listenable `NavigatorController<R>` for retained route views, including
  root-safe pop, replace and reset operations, and a `run_widget` back handler
  hook for application-owned stack integration. `MaterialApp::with_navigator`
  combines the controller's route view with the app theme.
  Dynamic palette generation and most of the Material component catalog remain
  open.

- Add `FocusScopeNode` / `FocusScope` to group retained text/button targets,
  queue initial requests, explicitly traverse mounted targets, and cycle with
  Tab / Shift+Tab. Nested Flutter focus policies remain unfinished.

- Connect inherited `FocusNode` handles to retained `GestureButton` controls as
  well as text fields, preserving one-control focus ownership.

- Add an application-owned `FocusNode` that queues pre-mount focus requests,
  exposes focus changes as a Listenable, and attaches through `Focus` to a
  descendant `TextFormField`; full Flutter focus scopes and traversal remain open.

- Add `TextEditingController` with validated UTF-16 selection/composition offsets
  and a retained `TextFormField` adapter for forms, including reset, callbacks,
  validation feedback, read-only/password modes and lazy-list focus retention.
  The adapter uses egui and does not claim Material `EditableText` or platform
  IME/accessibility parity.

- Add form-wide automatic validation policies, related-field revalidation, reset batching, unfocus targets and bounded deferred passes with observable failures; require native error clearing before resubmission.

- Add retained typed forms with nearest-scope owned registration, validation/save/reset, field auto-validation, error/interaction state and callback supersession guards; add a gallery form and shared native input probe.
- Record the gallery aspect-ratio child’s allocated constraints before screen translation, avoiding f32 endpoint-cancellation noise in geometry traces while retaining strict pixel checks.

- Add eager retained Wrap rows/columns with run and child alignment, direction-aware placement, clipping, pure sizing/intrinsic/baseline queries and native responsive swatch checks; start compact native pan probes deeper inside their shared detector to avoid system back gestures.

- Add retained FractionallySizedBox with checked tight fractional child constraints, aligned overflow, intrinsic/baseline queries and child retention; compose it with LimitedBox in the native gallery probe.

- Add retained LimitedBox constraints for unbounded axes, preserving parent minimums, keyed children, pure queries and reported baselines.

- Keep gallery animation controls fully visible on compact screens by stacking the baseline demonstration; require full ticker-button bounds and exercise compact/wide native resizing.

- Add retained AspectRatio layout with checked constraint fitting, pure queries, baseline forwarding and native ratio-child geometry checks.

- Add generic AlwaysStoppedAnimation values and checked ReverseAnimation views that reverse value/status while retaining owned listener cleanup and typed tween composition.

- Retry failed transition subscriptions when the same source is rebound, restoring future animation notifications while retaining child state.

- Add retained SizeTransition, AlignTransition and DecoratedBoxTransition with owned source links, typed sample errors, pure size queries and child-preserving layout/paint updates; add Alignment interpolation and native clipped-marker checks.

- Add typed driven animations, shared mutable value/curve tweens, callback/constant mappings, function composition and weighted sequences; preserve custom normalized interpolation contracts and validate explicit extrapolation; drive the gallery marker with a Vec2 tween.

- Add a generic Animation value/status contract, checked cubic/flipped curves and derived CurvedAnimation with latched forward/reverse easing, owned subscription cleanup and reentrant sample guards; exercise derived marker geometry in native probes.

- Retain requested lazy item subtrees with counted owned/declarative keep-alive requests, key-index remapping, per-item build contexts and offstage keyboard activity; add a native row-owned counter retention probe.

- Add retained Offstage subtrees with measured hidden children, preserved state/focused keyboard input, canceled pointer capture, clipped backend output and desktop accessibility hiding; keep animations active unless explicitly muted.

- Add finite fixed-extent lazy ListView builders with bounded cached ranges, stable item keys, rebased row placement and existing viewport input; add a 10,002-row native gallery probe.
- Make the gallery renderer pixel profile explicit with dithering disabled on both hosts; retain strict color/glyph gates and discard stale smoke result JSON before a run.
- Add layout-time widget builders with keyed/inherited child retention, batched layout transactions, pure-query errors and bounded convergence; exercise scroll content construction through native probes.
- Add retained proportional scrollbars with axis/reverse geometry, captured thumb drags, track paging and wheel fallthrough; protect drag ownership from callback-created commands.
- Add focused retained viewport keyboard scrolling, Tab/blank-tap focus, child focus preservation and an opt-out; native probes now require key-driven movement and reset pixels.
- Add separate-process Android OS mouse-wheel injection and strict result validation to the ordinary APK runtime probe; rendered wheel/reset evidence is required before reporting success.

- Add axis drag recognition and named horizontal/vertical recognizers with primary update/release metadata, axis-projected fling classification and orthogonal viewport competition; keep unrestricted pan as the default.

- Route immediate wheel/point-scroll signals through shared hit paths and the reentrant binding queue, with first-willing resolution, viewport unit conversion and basic edge handoff; add real Linux wheel/reset probes.

- Add retained eager SingleChildScrollView layout/clipping, horizontal/reverse offsets, captured pan input and deferred metrics; preserve children while sequence keys cancel changed gesture owners; add native scroll/reset probes.

- Add observable scroll positions, validated dimensions, drag/programmatic/fluid-release motion and owned multi-client controller attachments; full trackpad and platform scroll integration remain pending.

- Drive checked physics simulations through bounded animation controllers with forward/backward status, muting/cancellation, reentrant sampling and explicit Failed outcomes; add a native spring marker and probes.

- Add pure checked friction, bounded contact and spring simulations with explicit tolerances and all damping regimes; scroll integration remains pending.

- Shared Rust desktop and Android application model with an egui/wgpu renderer.
- Navigation, signals, background tasks, themes, localization and JSON snapshots.
- Embedded assets, density variants and a bounded decoded-image cache.
- Constraint layout, retained keyed components and typed inherited values.
- Foreground render-object paint phases and retained solid/border DecoratedBox.
- Frame-driven animation controllers with forward/reverse/repeat, observable builders, cancellation futures and manual muting.
- Nested TickerMode and element-managed animation lifetime, including safe cancellation during listener-triggered unmount.
- Typed implicit TweenAnimationBuilder with continuous retargeting and post-pass completion callbacks.
- Reentrant gesture arena with eager/deferred resolution, hold/release/sweep, cancellation and pointer-generation safety.
- Explicit pointer router with per-pointer/global subscriptions, owned cleanup tokens, weak handles and reentrant dispatch.
- Primary tap/pan recognizers with arena-gated completion, configurable slop/start position, normalized samples, cancellation and reentrant tracking.
- Ordered layout hit paths, opaque/deferred/translucent behavior, shared root input binding and retained GestureDetector with safe callback updates/unmount cleanup.
- Shared-frame collection across roots, layer/clip/modal ordering, hidden-root cancellation and opt-in GestureButton with arena pointer actions, keyboard focus and desktop Click-action bridging.
- Bounded quadratic velocity estimation, configurable release/fling thresholds and rich DragEndDetails; PanCallbacks.on_end now takes details instead of PointerEvent.
- Retained paragraphs with styled spans, wrapping, line limits/ellipsis, intrinsic sizing and real alphabetic baselines.
- Inherited Text/DefaultTextStyle, nested span styles, explicit linear text scaling and line-limit overrides.
- Inherited models with aspect subscriptions, selective notifications and nested fallback.
- ChangeNotifier/ValueNotifier, merged sources, scoped listeners, inherited notifier and builder adapters.
- Native Android lifecycle handling and smoke-test tooling.
- Android launch/resume probes require a fresh native resume and focused GPU presentation; stale geometry logs cannot satisfy readiness.
- Android EGL requests RGBA8 native surfaces; generated apps pin the reviewed renderer patch.
- CLI starter apps with pinned GitHub dependencies and local contributor mode.

Experimental APIs; full Flutter parity and macOS runtime verification remain open.
