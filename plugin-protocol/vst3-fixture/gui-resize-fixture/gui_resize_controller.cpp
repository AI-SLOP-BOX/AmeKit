// GUI resize fixture edit controller implementation.
#include "gui_resize_controller.h"
#include "gui_resize_view.h"

#include <cstring>

namespace Steinberg {
namespace Vst {

tresult PLUGIN_API GuiResizeController::initialize (FUnknown* context)
{
	return EditController::initialize (context);
}

IPlugView* PLUGIN_API GuiResizeController::createView (FIDString name)
{
	if (name && std::strcmp (name, ViewType::kEditor) == 0)
		return new GuiResizeView ();
	return nullptr;
}

} // namespace Vst
} // namespace Steinberg
