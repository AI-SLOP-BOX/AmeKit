// Multi-output fixture factory (category: Fx, one stereo input and
// four stereo output buses — Main + Aux 1..3).
#include "multiout_controller.h"
#include "multiout_ids.h"
#include "multiout_processor.h"

#include "public.sdk/source/main/pluginfactory_constexpr.h"
// Via -I"$OUT/inc" in build.sh (like gui_factory.cpp), so a custom
// build.sh out-dir works instead of only the /tmp/vst3fix default.
#include "projectversion.h"

#define stringPluginName "HirariMultiOut"

BEGIN_FACTORY_DEF ("Hirari", "https://hirari.invalid", "hirari@hirari.invalid", 2)

DEF_CLASS (Steinberg::Vst::MultiOutProcessorUID, Steinberg::PClassInfo::kManyInstances,
           kVstAudioEffectClass,
           stringPluginName,
           Steinberg::Vst::kDistributable,
           "Fx",
           FULL_VERSION_STR,
           kVstVersionString,
           Steinberg::Vst::MultiOutProcessor::createInstance,
           nullptr)

DEF_CLASS (Steinberg::Vst::MultiOutControllerUID, Steinberg::PClassInfo::kManyInstances,
           kVstComponentControllerClass,
           stringPluginName " Controller",
           0,
           "",
           FULL_VERSION_STR,
           kVstVersionString,
           Steinberg::Vst::MultiOutController::createInstance,
           nullptr)

END_FACTORY
