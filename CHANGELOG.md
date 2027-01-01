# Changelog

## 0.15.0

- Update applications that share chart widgets and geometry with Kartis to Glory and glory-style 0.15.
- The showcase uses Sapid 0.15.1. The native example and scroll tests use Apace 0.7.0 and require Rust 1.100.
- The Kartis library continues to support Rust 1.99.

## 0.14.1

- Browse the redesigned chart explorer with updated colors, simpler navigation and keyboard shortcuts.
- Chart geometry now comes from `glory-style`. Chart interactions share checkpoints across updates.
- Update applications that pass widgets into Kartis to Glory 0.14.2. The native example uses Apace 0.6.1 and the showcase uses Sapid 0.14.0 from crates.io.

## 0.13.0

- Chart widgets and demos use Glory 0.13.0 from crates.io. Native tests use Apace 0.6.0. Update both Kartis and Glory when passing Glory widgets into Kartis.
- Widget integration is now gated behind the default `widget` feature so offline SVG and CPU raster exporters can disable default features without pulling in the Glory UI runtime.
- Chart surfaces commit layouts from a single candidate, and Funnel and Waffle share SVG placement, rollback, listener registration, and frame guards.

## 0.11.0

- Chart widgets and demos use Glory 0.11.0 from crates.io. Native tests use Apace 0.5. Update both Kartis and Glory when passing Glory widgets into Kartis.
- Browser Tree mounts and Radar and Choropleth configuration use typed builders and option structs. Imports of less common types may need to point to their defining modules. Enable `text-wrap` when using the text-wrapping APIs.
- SVG marks that share a plot clip reuse a single rectangular clip definition in static and browser rendering.
- The showcase adds live palette swatches, editable JSON for supported charts, a Glory mount example, and streaming WASM loading progress.

## 0.10.1

- Queued brush updates apply in submission order, so a selection can use a configuration submitted earlier in the same frame.
- Point meshes build their search index in place. Chart surfaces reuse the admitted scene when all series are visible.
- Tree Canvas uses the mount window for the initial pixel ratio. The linear scale documentation explains how decimal endpoint behavior differs between legacy and configured ticks.
- The showcase renders thumbnails near the viewport, uses Sapid Select for chart settings, and reports its Cargo package version in the build manifest.

## 0.10.0

- Chart widgets, examples and the showcase use Glory 0.10.0 from crates.io. Applications that pass Glory widgets into Kartis should update both dependencies together.

## 0.3.0 — 2026-11-22

- Kartis widgets and examples use Glory 0.9. Native chart tests exercise independent trackpad gestures against Apace 0.4.
- Chart family transitions preserve partial Canvas frames. The Glory showcase retains unchanged SVG and Canvas marks.

## 0.2.0 — 2026-11-17

- A public 35-family chart playground adds categorized navigation and search, real Rust SVG previews, SVG/Canvas switching, configurable layouts, author data and core Rust call panels, theme switching and SVG export. Rust property springs animate dataset updates with presets, interruption, autoplay and reduced-motion support. The world-map examples use 175 explicitly documented non-Antarctic regions from the attributed Nivo dataset.

- Release CI includes the reusable showcase build and browser checks. Expensive Tree, Waffle and Funnel acceptance cohorts run in isolated parallel groups with their original commands, inputs and gates. Fresh runners create the normal Cargo metadata target directory before opening verification logs.

- Funnel body/border springs now retain source-key state while their paint Mark is absent. Dormant geometry and explicit style targets keep ticking without adding ink or input; source removal discards the state. Public part-role queries and a one-shot all-source stage factory support genuinely captured custom collapsed targets, with validation and live-plus-dormant work budgets.

- `FunnelMotion` adds independent path-progress and property springs over the captured target Scene. Dedicated SVG owners support automatic/manual clocks, reduced motion, same-cohort animated layer/tooltip Bonds and native motion certificates. Real native paths retain identity through journaled adoption; precommit placement failures restore attributes, position and focus. New and removed roles follow Nivo's immediate keyed-map behavior without invented exit ghosts. Pure sampled Scenes remain usable by SVG, Canvas and raster renderers.

- `FunnelDataFrame<D>` and `BrowserFunnelData<D>` retain opaque application data through style/size/stage factories, annotations, legacy role Widgets, literal layers, native events, hit snapshots and standard/custom tooltips. Raw data needs no Clone, PartialEq, Debug or serialization trait. A complete private source snapshot adopts raw data and projection together; raw-only updates remain observable, historical input retains its admitted source, and camera/program/hidden changes reuse captured factories.

- CI verifies workflow syntax with a pinned, checksum-verified actionlint and runs the literal Funnel SVG, native-hook/tooltip and bound-annotation browser suites at both DPRs.

- Funnel annotations bind typed IDs or predicates to the complete computed source and render circle, dot, rectangle and custom Scene notes in a literal SVG layer. Frame replacement preserves the original source capture, and annotation paint remains separate from business event targets. Shared native label strokes support SVG, Canvas and CPU raster rendering; zero-size shapes preserve no-ink behavior and inactive strokes preserve color-glyph fills.

- Dedicated SVG Funnel owners add independent Enter, Move, Leave and Click hooks with original browser events and immutable source provenance. Opt-in standard tooltips render literal labels and cached formatted values; custom tooltips retain Glory state and focus by revision. Source, layers and tooltip data adopt together, callback failures stay observable, and failed UI remains hidden until replacement. Five browser configurations at two DPRs pass 2,000 frames, 160 rejected transactions and 20 negative controls. Chromium screenshot contexts explicitly disable GPU; this native-input matrix excludes Spring.

- Funnel SVG function layers support literal omissions, repetitions and retained Glory whole-layer components over one captured business source. Constructor style results survive absent ink, while original profile geometry remains distinct from custom Scene paint. A dedicated SVG owner adopts source, current state, camera and component data together, preserves state by occurrence identity, and handles owned-carrier rejection separately from deferred UI errors. Native body input follows actual SVG occurrence ownership and browser paint semantics.

- Waffle group color, value formatter and border functions resolve once in source order, including hidden, zero and overflow groups, followed by one shared empty-cell border template. Resolved styles reach cells, areas, legends, typed interaction and custom cell geometry. An owned generic data frame retains arbitrary application fields in real Glory cell components without requiring application data to implement Clone or PartialEq; capture identity keeps raw-only updates observable.

- Add dedicated literal Waffle SVG programs with ordered/repeated Cells, transparent group Areas, configured native Legends and retained Glory whole layers. Projected and raw-data owners share complete layer/tooltip/native-event snapshots without cloning application data; four native group hooks preserve original events. The new IndependentRound SVG profile accepts oversubscribed totals and corner-connected polygon contours while legacy layout/Vec behavior remains unchanged. Shared live/pending budgets and owned placement journals protect candidate admission; postcommit UI failures require revision remount. A stable native-content paint boundary addresses the reproduced tooltip-hide edge artifact while retaining exact rollback PNG checks. Independent native-pattern tile controls, real ResizeObserver and stop guards extend the runtime checks. The complete matrix passes 10 contexts, 40 profiles, 2280 captures, 2160 operations, 280 rejections and 20 DOM negative controls; independent readback also passes, including all 3100 decoded PNGs. See [verification](docs/verification.md#development-waffle-literal-svg-layers).

- Ordinary SVG Tree motion emits one Scene-extras occurrence after links, nodes and labels. Real unowned annotations render once while mixed source order still requires an explicit literal program.

- Add SVG Tree property springs: independent Node/Link/Label tracks, velocity-preserving retargets, automatic RAF and exact manual steps, retained Glory component exits and reentry, dynamic configuration, reduced motion and atomic budget rejection. Source/layer/tooltip adoption keeps sampled ink separate from target event data. Custom animated layers share the same clock; camera, CSS scaling and hidden-series changes retain component state. Canvas/Radial springs and GPU/worker rendering remain deferred.

- SVG Tree link tooltip presentation adds complete source/target data, a retained Glory component and cursor anchors. Node and link cards share a source adoption boundary while preserving separate local state; native link selection does not require an application mouse callback. A fixed browser matrix covers native SVG input, natural-size anchors, retained state, source coherence, rejection recovery and cleanup; Chromium test contexts record their explicit `--disable-gpu` launch configuration.

- Tree node and link native-event channels add seven independent typed hooks per role, shared raw/computed event data, accepted source and occurrence provenance, explicit Glory element bindings and a separate callback registration lifecycle. Native component activity and handled-target double-click behavior are opt-in; Canvas supports node hooks with declared source-model phases. Routing, immutable event data, accepted provenance and lifecycle controls are verified across five browser configurations and two DPRs.

- Tree SVG programs add literal omissions, repeats and ordered whole-layer Glory subtrees with complete typed Tree data. Native SVG views, source Widgets and Mesh input retain original business identities; shared accepted frames support retained state, explicit current-node actions, camera changes and bounded live/pending components. Full-Scene carriers and an HTML camera support positioned content across browser engines. Owned carrier failures reject before data adoption; Glory's deferred managed-backend writes retain their separate error and remount boundary.

- Opt-in Tree node tooltips expose accepted raw/computed node data to retained Glory components, with fixed/cursor positioning and nine natural-size anchors. Tooltip selection stays separate from source picking and activity; source and component data share adoption. Rejected component replacements keep native input on the accepted component until an explicit retry, and rejected resets retain their accepted target. Existing defaults remain unchanged. Browser input, positioning, retained state, rejection, recovery and cleanup are covered across five browser configurations and two DPRs.

- Native Tree Canvas callbacks receive one shared real 2D context for nodes, links, labels and repeatable custom layers. Authoritative Canvas layouts retain disabled-link styles and all computed labels without replaying factories. A sealed browser program joins source/activity and typed top-overlay components, preserves accepted pixels on rejection, redraws view changes outside Engine borrows, and exports accepted native PNGs without reevaluating callbacks. SVG/source-ordered components, arbitrary custom-pixel picking, Spring exits, Widget export and GPU/worker rendering retain their separate contracts.

- Real Tree label components join node/link Widgets in one transactional Scene component packet, with stable source keys, complete label/font/clip metadata and browser affine subtree placement. Label replacement preserves node picking; native automatically transformed components are explicitly rejected. Native Canvas callbacks use their separate paint program; Widget export remains separate work.
- Native label replacement remaps remaining font, whitespace, clip, measurement and collision-priority metadata to the actual paint pool. Browser label carriers keep exact local pixel dimensions for identity poses as well as rotated subtrees, avoiding compounded percentage rounding in partially clipped labels.

- Tree native pointer ownership defers automatic activity and click-target replacement through primary mouse/pen release, while source pan/brush painting can continue. Accepted explicit updates cancel the old press; precommit rejection preserves it. Effective Controlled/Series policy is readable and caller-selected Series is honored. Overlay and ordered typed hosts report postcommit dynamic UI errors on the adopted frame.
- Tree input ownership includes its actual Surface and sibling Widget overlay. Synchronous focus restoration during a browser frame preserves native hover, and outside-frame Widget focus retains its existing shared-chart behavior.
- Tree activity adds four borrowed active/inactive diameter/thickness modifiers, independent ancestor/descendant node/link flags, and fixed-depth color inheritance. A public BrowserTree owner drives activity from native pointer intent and transactionally adopts Scene, activity and typed retained Widgets; it preserves strict geometry picking while offering a separate nearest-node activity mesh.

- The earlier immediate pointer move/down/up race is addressed by the pointer ownership lifecycle above; the original failed browser run is retained in the verification history.

- Five borrowed Tree functions configure node diameter/fill, computed-link width/color and drawing labels. Resolved geometry, label spacing and typed Widget metadata share one accepted layout; the existing static projection inset and raw business labels are preserved. The activity constructor adds four modifiers and fixed-depth color inheritance separately.

- Eight borrowed Stream functions configure layer labels/colors, per-value formatting, area borders and per-dot size/color/border width/border color. They resolve during the authoritative build and compose with custom dot geometry; formatted summaries reuse the last sample result. Existing default output and hidden-source admission are retained.

- Typed Tree layouts expose complete original flat input, computed topology, raw/aggregate values and true link endpoints. Live node/link components share one strict composition stage and preserve original anchors across legal custom Path edits. Tree node radii now accept exact zero; existing default Scene/SVG output is retained.

- Funnel color, value formatter, computed border and label functions compose with custom stage geometry. Typed live body, border and separator roles share complete source, computed profiles and owned labels; original profile geometry remains available separately from custom ink.

- Typed live Network link components share complete node/edge state, exact original bits and midpoint anchors. Mixed node/link composition uses one strict force/Scene/Widget stage, preserving explicit index identity and native source ordering.

- Live Network node Widgets retain current force state across ticks, source-node dragging, CSS resize/scale, graph replacement and strict node/link composition. Candidate heat/revision and owner snapshots commit with child data; callback stop and idle hover preserve bounded work and cleanup.

- Typed live Swarm node Widgets retain complete owned original input, packed indices, group metadata, collision discs and resolved scales across semantic, CPU-image and SVG/Canvas hosts. Complete preflight precedes placement callbacks; original value/size signed-zero changes refresh retained children.

- Keep original signed-zero source updates observable in live Bump, Scatter, Bar, Stream, Heatmap and Bullet Widget payloads without rebuilding retained children, including preceding original Bullet interval endpoints. Heatmap and Stream source guards reject forged original-value/category sign changes before callbacks.

- Shared typed live hierarchy node components retain the owned original flat tree, raw/aggregate weights, focus metadata and current labels across Treemap, CirclePacking and Icicle.

- Typed Bump point Widgets retain original series, nullable ranks and category identities, sharing measured source anchors and transactional composition across Glory hosts.

- Measured Bar Widget packets retain shared original nullable series/categories, raw/displayed intervals, original rectangles/endpoints and current owned labels/clips. Factory layouts preserve ordinary Bar rendering, typed Path anchors and controlled opacity; the frame helper retains accurate plot metadata even when no bars are emitted.

- Typed Scatter node Widget packets retain shared complete original series, raw XY identity and current computed sites. Full source/layout validation precedes placement callbacks; actual zero-size/transparent/off-plot roles use the existing measured lifecycle, composition and publication contracts without changing the public ScatterLayout structure.

- Explicit Waffle occupied-group event regions retain original cell paint, one real canonical control per group and physical cell aliases. Common semantic, browser and CPU-image input separates full-slot business selection from actual painted hits; validated half-open rectangles follow the accepted camera and transactional frame publication.

- Stream dot Widgets carry shared original series, nullable sampling provenance and configured stack positions into typed live components. Complete source preflight precedes placement callbacks. Bound Chart Widget placement now resolves accepted interaction anchors for custom Paths without inferring an ink center.

- CPU image Charts accept explicit PaintedGeometry SceneInteraction bindings alongside live typed Widgets. The physical View input uses the accepted absolute image camera, preserves nullable source values and aliases, and shares PNG publication rollback with controls and Widget data.

- Typed HeatMap and Waffle cell Widget adapters retain original nullable inputs and input indices, or shared owned Waffle group snapshots including empty cells. Measured packets compose with existing strict/source-order hosts. Explicit typed packets can attach to actual decorative marks without inventing business labels, source controls or picking sites; untyped eligibility remains unchanged.

- Browser Scene-order live Widget composition interleaves SVG/Canvas source runs and retained components, applies enclosing group opacity once, and uses actual painted-alpha native pointer companions to prevent covered Widget click-through. Shared checked paint plans and transactional cross-parent placement retain component identity; native same-layer input and live Widget exports remain open.

- Transactional live Widget composition builds hidden candidate children before semantic/raster/browser publication and suppresses selected source mark ink and physical picking. Authored Scene data, labels and logical controls remain. Failed construction or publication retains the preceding accepted frame, and pending candidate children have a bounded scoped budget. This composition entry stays in the top Widget layer; the separate browser Scene-order entry supports interleaving. Widget Scene export remains a separate gap.
- Typed live Glory plot Widget packets pair accepted geometry and owned metadata across semantic, CPU-image and SVG/Canvas browser hosts. Metadata-only updates retain child identity and state; invalid packets retain accepted frames. Bullet range/measure/marker adapters expose current part metadata, including constant-domain markers. Child construction failures retain the prior child with the accepted new data, following the existing local revision policy.
- Borrowed Swarm node geometry/paint factories, original packed origins and collision discs, explicit painted host bindings and real Memory/raster/browser acceptance.
- Borrowed Network link factories with node glyphs and explicit relations, plus retained BrowserNetwork link rendering across force ticks, dragging, resize and source replacement. Callback stop/reentry is checked without holding renderer state across user code.

- Repeated and fully constant piecewise domain knots with native-transformed tie selection, whole-domain clamp and explicit inverse-branch semantics. Line and Scatter preserve projected points and complete viewport breakpoints, including constant windows and reset. Fixed logarithmic primitives correct two earlier SymLog rounding differences; Web signed powers use the actual browser's Math.pow.
- Albers USA point/inverse primitives with explicit region provenance and bounded planar rectangle clipping.
- Dedicated Albers USA World/Data polygon maps with shared component/fit budgets, canonical feature identity, shared color scales, selected-region symbol/glyph/location-label masks and browser/native region-aware inverse adapters.
- Component-preserving Albers USA lines and graticules with shared budgets, full-ink native rectangle clipping, per-region provenance and one canonical typed source control. Default Glory tooltips preserve nullable source values and refresh on metadata-only changes; source line values are formatted once. Browser input and editable-label acceptance covers SVG/Canvas, actual view transforms and known-region picking.
- Correct binary64 rounding for optional GeoJSON numeric parsing through serde_json's float_roundtrip profile.
- Independent Bump endpoint text factories, composable with borrowed point geometry while preserving source labels and interaction identity.
- Borrowed Bullet range/measure/marker geometry factories, resolved-scale composition and typed original-position interaction.
- Borrowed Waffle cell geometry/paint factories, including empty-cell styling and stable logical slot interaction.
- Explicit Calendar year-label before/after placement, offsets and borrowed year text factories.
- Explicit label whitespace preservation across SVG, Canvas, raster and Glory Text, with mode-aware measurement and metadata remapping.
- Source compatibility: `SceneTypography` and `SemanticTextRequest` gain public fields; complete struct literals must be updated. These changes are not part of the published 0.1.0 package.
- Measurement-driven word/grapheme wrapping, transactional Scene label replacement, and real-font raster measurement.

- Data-space parallel-axis filtering with transactional updates and preserved full-data scales.
- Borrowed Funnel stage geometry factories with shared rendering and typed interaction.
- Funnel SVG/Canvas/CPU export example and browser comparison tooling.

## 0.1.0

First release of Kartis, a Rust chart library for Glory.

- Shared chart scenes for SVG, browser Canvas, Glory widgets, and optional CPU raster rendering.
- Cartesian, radial, statistical, hierarchy, flow, geographic, and time-based chart layouts.
- Scales, axes, legends, annotations, typed interactions, viewport controls, and motion.
- Optional GeoJSON, time-zone, text shaping, and bidirectional raster text support.
- English and Simplified Chinese documentation and runnable examples.

This release does not include a GPU renderer. See the
[feature gap list](docs/feature-gaps.md) for remaining differences from D3 and Nivo.
