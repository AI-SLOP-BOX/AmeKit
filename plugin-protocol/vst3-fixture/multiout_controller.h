// Multi-output fixture edit controller (parameterless).
#pragma once

#include "public.sdk/source/vst/vsteditcontroller.h"

namespace Steinberg {
namespace Vst {

class MultiOutController : public EditController
{
public:
	tresult PLUGIN_API setComponentState (IBStream* state) SMTG_OVERRIDE;

	static FUnknown* createInstance (void*) { return (IEditController*)new MultiOutController (); }
};

} // namespace Vst
} // namespace Steinberg
