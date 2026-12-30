// GUI resize fixture edit controller: hands out the resizable
// X11 GuiResizeView (see gui_resize_view.h).
#pragma once

#include "public.sdk/source/vst/vsteditcontroller.h"

namespace Steinberg {
namespace Vst {

class GuiResizeController : public EditController
{
public:
	tresult PLUGIN_API initialize (FUnknown* context) SMTG_OVERRIDE;
	IPlugView* PLUGIN_API createView (FIDString name) SMTG_OVERRIDE;

	static FUnknown* createInstance (void*) { return (IEditController*)new GuiResizeController (); }
};

} // namespace Vst
} // namespace Steinberg
