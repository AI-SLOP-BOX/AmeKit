// Multi-output fixture controller (no parameters; stateless).
#include "multiout_controller.h"
#include "pluginterfaces/base/ibstream.h"

namespace Steinberg {
namespace Vst {

tresult PLUGIN_API MultiOutController::setComponentState (IBStream* state)
{
	return state ? kResultOk : kInvalidArgument;
}

} // namespace Vst
} // namespace Steinberg
