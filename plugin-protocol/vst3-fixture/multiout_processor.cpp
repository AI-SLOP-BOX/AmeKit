// Multi-output effect fixture processor: input copied to each of up
// to four stereo output buses at 1 / 2^b gain.
#include "multiout_processor.h"
#include "pluginterfaces/base/ibstream.h"

#include <algorithm>

namespace Steinberg {
namespace Vst {

static float busGain (int32 bus)
{
	switch (bus)
	{
		case 0: return 1.f;
		case 1: return 0.5f;
		case 2: return 0.25f;
		default: return 0.125f;
	}
}

tresult PLUGIN_API MultiOutProcessor::initialize (FUnknown* context)
{
	tresult result = AudioEffect::initialize (context);
	if (result == kResultTrue)
	{
		addAudioInput (STR16 ("AudioInput"), SpeakerArr::kStereo);
		addAudioOutput (STR16 ("Main Out"), SpeakerArr::kStereo);
		addAudioOutput (STR16 ("Aux 1"), SpeakerArr::kStereo);
		addAudioOutput (STR16 ("Aux 2"), SpeakerArr::kStereo);
		addAudioOutput (STR16 ("Aux 3"), SpeakerArr::kStereo);
	}
	return result;
}

tresult PLUGIN_API MultiOutProcessor::setBusArrangements (SpeakerArrangement* inputs, int32 numIns,
                                                          SpeakerArrangement* outputs, int32 numOuts)
{
	if ((numIns == 0 || (numIns == 1 && inputs[0] == SpeakerArr::kStereo)) && numOuts >= 1 &&
	    numOuts <= 4)
	{
		for (int32 bus = 0; bus < numOuts; ++bus)
		{
			if (outputs[bus] != SpeakerArr::kStereo)
				return kResultFalse;
		}
		return AudioEffect::setBusArrangements (inputs, numIns, outputs, numOuts);
	}
	return kResultFalse;
}

tresult PLUGIN_API MultiOutProcessor::process (ProcessData& data)
{
	if (data.numOutputs == 0 || data.outputs == nullptr)
		return kResultOk;
	const bool hasInput = data.numInputs > 0 && data.inputs != nullptr;
	const int32 frames = data.numSamples;
	const int32 buses = std::min<int32> (data.numOutputs, 4);
	for (int32 bus = 0; bus < buses; ++bus)
	{
		const float gain = busGain (bus);
		auto& out = data.outputs[bus];
		for (int32 channel = 0; channel < out.numChannels; ++channel)
		{
			float* dst = out.channelBuffers32[channel];
			if (!dst)
				continue;
			const float* src = nullptr;
			if (hasInput && channel < data.inputs[0].numChannels)
				src = data.inputs[0].channelBuffers32[channel];
			for (int32 frame = 0; frame < frames; ++frame)
				dst[frame] = (src ? src[frame] : 0.f) * gain;
		}
	}
	return kResultOk;
}

tresult PLUGIN_API MultiOutProcessor::setState (IBStream* /*state*/)
{
	return kResultOk;
}

tresult PLUGIN_API MultiOutProcessor::getState (IBStream* /*state*/)
{
	return kResultOk;
}

} // namespace Vst
} // namespace Steinberg
