# VST3 fixture plugins

Hand-built `.vst3` bundles the worker smoke / sandbox tests host.
Built by `./build.sh [out-dir]` (default `/tmp/vst3fix`) against a
Steinberg VST3 SDK checkout:

```sh
AMEKIT_VST3_SDK=~/vst3sdk ./build.sh [out-dir]   # legacy HIRARI_VST3_SDK also accepted
```

Output layout follows the existing convention:
`<name>.vst3/Contents/<arch>-linux/<name>.so`.

| Bundle | Sources | Exercises |
|---|---|---|
| `adelay.vst3` | SDK adelay sample | Effect load / render / state (no editor) |
| `hirarisine.vst3` | `sine_*` in this directory | Instrument load / MIDI note-on (no editor) |
| `hirari-gui.vst3` | `gui_factory.cpp`, `gui_controller.*`, `gui_view.*` + `sine_processor.cpp` | Stock GUI fixture: real X11 editor attach (below) |
| `hirari-gui-resize.vst3` | `gui-resize-fixture/gui_resize_*` + `sine_processor.cpp` | Resize-capable GUI fixture: attach-time `resizeView` handshake (below) |

The two GUI bundles are Linux-only (X11, `-lX11`) and share the
sine processor (and its class UIDs); only the controller/view and
the plug-in name (`HirariGui` vs `HirariGuiResize`) differ.

## Which GUI fixture exercises which path

### `hirari-gui.vst3` (stock, fixed size)

- View is a fixed 320x240 `CPluginView` rect, `canResize()` is the
  `CPluginView` default (`kResultFalse`), `onSize()` is the base
  implementation, and the view **never calls `resizeView`**.
- Exercises: sandboxed editor attach only. The host publishes the
  `getSize()` preferred size (320x240) and seeds the requested
  size from it; the resize-requested (dirty) flag stays clear.

### `hirari-gui-resize.vst3` (resize variant)

- View starts at 320x240, `canResize()` returns `kResultTrue`
  (any positive size accepted by `checkSizeConstraint()`), and
  `onSize()` records the new rect (`CPluginView::onSize`, so
  `getSize()` reflects it) and resizes the X11 window.
- **When the resize fires:** at the end of `attachedToParent()`
  (i.e. during the host's `attached()` call, after the X11 window
  is created/mapped), if a plug frame exists it calls
  `IPlugFrame::resizeView(this, 640x480)`. It deliberately does
  **not** resize itself first — per the `IPlugView` contract the
  platform representation only changes in `onSize()`.
- Exercises: the pending-resize flush. A host that installs its
  `IPlugFrame` before `attached()` but only marks the view
  attached afterwards must record this pre-attach `resizeView()`
  and complete the handshake post-attach with `onSize(640x480)` —
  `EditorPlugFrame::flushPendingResize` in `../vst3/vst3_adapter.hpp`.
  Mailbox-visible result: requested = 640x480 with the dirty flag
  set (until the host acks, which clears only the flag), and
  preferred follows `getSize()` to 640x480. A fresh attach (e.g.
  after a worker restart) re-fires the same request, because each
  `createView()` makes a new view.

## Running the Hirari GUI test against these fixtures

The ignored test `vst3_gui_fixture_editor_attach_preferred_size_and_clean_close`
(`hirari-core-bridge/tests/plugin_sandbox_workflow_parts/state_and_gui.rs`
in the Hirari tree) attaches the fixture through the sandboxed
worker under `xvfb-run` and asserts the preferred/requested
mailbox sizes. Env contract:

```sh
# Resize variant (640x480):
HIRARI_VST3_GUI_FIXTURE=<out-dir>/hirari-gui-resize.vst3
HIRARI_VST3_GUI_FIXTURE_EXPECTED_REQUESTED=640x480
# Stock variant: HIRARI_VST3_GUI_FIXTURE=<out-dir>/hirari-gui.vst3
# and EXPECTED_REQUESTED unset (expects 320x240, dirty flag clear).

# Both runs additionally need:
HIRARI_PLUGIN_PATHS=<out-dir>            # sandbox discovery path
HIRARI_PLUGIN_HOST_BIN=<sdk-built worker>  # --capabilities must report vst3:true
# DISPLAY via xvfb-run -a
```

With `EXPECTED_REQUESTED` set the test also asserts the dirty
flag is set on attach and that acking clears only the flag
(requested size retained); without it, it asserts the flag stays
clear for the fixed-size stock fixture.
