// Multi-output effect fixture: one stereo input, four stereo output
// buses; bus b copies the input scaled by 1 / 2^b (1, 0.5, 0.25,
// 0.125) so a host test can tell the buses apart by level alone.
// Exists to verify end-to-end aux-bus output (probe reporting,
// worker bus activation, aux plane publishing, host routing) with
// a real VST3 instead of synthetic planes. UI-less by design.
#pragma once

#include "multiout_ids.h"
#include "public.sdk/source/vst/vstaudioeffect.h"

namespace Steinberg {
namespace Vst {

class MultiOutProcessor : public AudioEffect
{
public:
	MultiOutProcessor () { setControllerClass (FUID::fromTUID (MultiOutControllerUID)); }

	tresult PLUGIN_API initialize (FUnknown* context) SMTG_OVERRIDE;
	tresult PLUGIN_API setBusArrangements (SpeakerArrangement* inputs, int32 numIns,
	                                       SpeakerArrangement* outputs, int32 numOuts) SMTG_OVERRIDE;
	tresult PLUGIN_API process (ProcessData& data) SMTG_OVERRIDE;
	tresult PLUGIN_API setState (IBStream* state) SMTG_OVERRIDE;
	tresult PLUGIN_API getState (IBStream* state) SMTG_OVERRIDE;

	static FUnknown* createInstance (void*) { return (IAudioProcessor*)new MultiOutProcessor (); }

private:
	bool mProcessing {false};
};

} // namespace Vst
} // namespace Steinberg
