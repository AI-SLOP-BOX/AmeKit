// Multi-output fixture ids (mirrors the sine fixture layout).
#pragma once

#include "pluginterfaces/base/funknown.h"

namespace Steinberg {
namespace Vst {

// unique class ids (generated ad-hoc; a fixture only needs stability)
static DECLARE_UID (MultiOutProcessorUID, 0x4D3170A9, 0xC85B2F16, 0x93E04D5C, 0x6B18A2F7);
static DECLARE_UID (MultiOutControllerUID, 0x5E42B1BA, 0xD96C3E27, 0xA4F15E6D, 0x7C29B3E8);

} // namespace Vst
} // namespace Steinberg
