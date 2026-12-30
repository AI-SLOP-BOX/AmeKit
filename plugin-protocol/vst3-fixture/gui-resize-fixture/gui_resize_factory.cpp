// GUI resize fixture factory: sine processor + resizable X11-view
// controller. Mirrors ../gui_factory.cpp (same class UIDs, because
// SineProcessor points at SineControllerUID); only the plug-in
// name differs so the variant is distinguishable in scans.
#include "gui_resize_controller.h"
#include "sine_ids.h"
#include "sine_processor.h"

#include "public.sdk/source/main/pluginfactory_constexpr.h"
#include "projectversion.h"

#define stringPluginName "HirariGuiResize"

BEGIN_FACTORY_DEF ("Hirari", "https://hirari.invalid", "hirari@hirari.invalid", 2)

DEF_CLASS (Steinberg::Vst::SineProcessorUID, Steinberg::PClassInfo::kManyInstances,
           kVstAudioEffectClass,
           stringPluginName,
           Steinberg::Vst::kDistributable,
           "Instrument|Synth",
           FULL_VERSION_STR,
           kVstVersionString,
           Steinberg::Vst::SineProcessor::createInstance,
           nullptr)

// The sine processor points at SineControllerUID, so register the
// GUI resize controller under that UID.
DEF_CLASS (Steinberg::Vst::SineControllerUID, Steinberg::PClassInfo::kManyInstances,
           kVstComponentControllerClass,
           stringPluginName " Controller",
           0,
           "",
           FULL_VERSION_STR,
           kVstVersionString,
           Steinberg::Vst::GuiResizeController::createInstance,
           nullptr)

END_FACTORY
