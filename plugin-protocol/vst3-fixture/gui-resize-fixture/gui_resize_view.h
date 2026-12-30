// GUI resize fixture native view: like the stock gui_view (real X11
// child window) but resizable. The view starts at 320x240 and, at the
// end of attachedToParent(), asks the host for 640x480 via
// IPlugFrame::resizeView(). It deliberately does NOT resize itself
// before that call: per the IPlugView contract the platform
// representation only changes in onSize(), which the host must call
// after resizeView(). A host that records a resizeView() issued
// during attach (before its frame is marked attached) therefore has
// to complete the handshake post-attach -- exactly the pending-
// resize flush path (EditorPlugFrame::flushPendingResize in
// vst3_adapter.hpp) this fixture exists to regression-test.
// See ../README.md ("Which GUI fixture exercises which path").
#pragma once

#include "public.sdk/source/common/pluginview.h"

#include <X11/Xlib.h>

namespace Steinberg {
namespace Vst {

class GuiResizeView final : public CPluginView
{
public:
	GuiResizeView ();
	~GuiResizeView () SMTG_OVERRIDE;

	tresult PLUGIN_API isPlatformTypeSupported (FIDString type) SMTG_OVERRIDE;
	tresult PLUGIN_API canResize () SMTG_OVERRIDE;
	tresult PLUGIN_API checkSizeConstraint (ViewRect* rect) SMTG_OVERRIDE;
	tresult PLUGIN_API onSize (ViewRect* newSize) SMTG_OVERRIDE;

	//---from CPluginView---
	void attachedToParent () SMTG_OVERRIDE;
	void removedFromParent () SMTG_OVERRIDE;

private:
	void destroyWindow ();
	void drawContents ();

	Display* m_display {nullptr};
	::Window m_window {0};
};

} // namespace Vst
} // namespace Steinberg
