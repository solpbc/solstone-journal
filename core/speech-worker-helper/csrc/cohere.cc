// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#include <cmath>
#include <memory>
#include <stdexcept>
#include "sherpa-onnx/csrc/offline-cohere-transcribe-greedy-search-decoder.h"
#include "sherpa-onnx/csrc/offline-stream.h"
#include "sherpa-onnx/csrc/symbol-table.h"
#include "sherpa-onnx/csrc/math.h"
using namespace sherpa_onnx;

struct Korean {
  SymbolTable table;
  OfflineCohereTranscribeModel model;
  OfflineCohereTranscribeGreedySearchDecoder decoder{&model};
  FeatureExtractorConfig cfg;
  std::vector<int64_t> prompt;
  int eos;
  Ort::Value ctc{nullptr}, boundaries{nullptr};
  std::string text;

  static OfflineModelConfig Config(const char *encoder, const char *decoder, int threads) {
    OfflineModelConfig m;
    m.num_threads = threads;
    m.provider = "cpu";
    m.cohere_transcribe.encoder = encoder;
    m.cohere_transcribe.decoder = decoder;
    return m;
  }
  Korean(const char *enc, const char *dec, const char *tokens, int threads)
      : table(tokens), model(Config(enc, dec, threads)) {
    for (auto token : {u8"▁", "<|startofcontext|>", "<|startoftranscript|>",
                       "<|pnc|>", "<|verbatim|>", "<|ko|>", "<|endoftext|>"}) {
      if (!table.Contains(token)) throw std::runtime_error("missing prompt token");
      prompt.push_back(table[token]);
    }
    eos = prompt.back();
    prompt.pop_back();
    cfg.feature_dim = 128;
    cfg.low_freq = 0;
    cfg.high_freq = 8000;
    cfg.use_nemo_fbank = cfg.nemo_sample_variance = true;
    cfg.nemo_normalize_type = "per_feature";
    cfg.dither = 0;
    cfg.normalize_samples = true;
    cfg.remove_dc_offset = false;
    cfg.window_type = "hann";
    cfg.is_librosa = true;
  }
  int Decode(const float* x, int n, const float** scores, const float** edges,
             const char** result, int* length) {
    if (n <= 0 || n > 480000) return -1;
    OfflineStream stream(cfg);
    stream.AcceptWaveform(16000, x, n);
    auto features = stream.GetFrames();
    int frames = features.size() / 128;
    if (frames <= 2 || features.size() != 128u * frames) return -2;
    float peak = 0;
    for (float a : features) {
      if (!std::isfinite(a)) return -3;
      peak = std::max(peak, std::abs(a));
    }
    if (peak <= 1) return 0;
    auto mel = Transpose(features.data(), frames, 128);
    auto mem = Ort::MemoryInfo::CreateCpu(OrtDeviceAllocator, OrtMemTypeDefault);
    int64_t shape[] = {1, 128, frames};
    auto input = Ort::Value::CreateTensor(mem, mel.data(), mel.size(), shape, 3);
    ctc = Ort::Value(nullptr);
    boundaries = Ort::Value(nullptr);
    auto kv = model.ForwardEncoder(std::move(input), &ctc, &boundaries);
    if (ctc.GetTensorTypeAndShapeInfo().GetElementType() != ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT ||
        boundaries.GetTensorTypeAndShapeInfo().GetElementType() != ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT ||
        ctc.GetTensorTypeAndShapeInfo().GetShape() !=
          std::vector<int64_t>{1, (frames+7)/8, 14965} ||
        boundaries.GetTensorTypeAndShapeInfo().GetShape() !=
          std::vector<int64_t>{1, frames, 2}) return -4;
    auto decoded = decoder.Decode(std::move(kv.first), std::move(kv.second), prompt, eos, frames);
    if (decoded.size() != 1) return -5;
    if (decoded.front().guard) return decoded.front().guard;
    text.clear();
    for (int id : decoded.front().tokens) {
      if (!table.Contains(id)) return -6;
      text += table[id];
    }
    *result = text.data();
    *length = text.size();
    *scores = ctc.GetTensorData<float>();
    *edges = boundaries.GetTensorData<float>();
    return frames;
  }
};

extern "C" Korean* cohere_open(const char* encoder, const char* decoder,
                              const char* tokens, int threads) noexcept {
  try {
    return new Korean(encoder, decoder, tokens, threads);
  } catch (...) {
    return nullptr;
  }
}

extern "C" void cohere_close(Korean* recognizer) noexcept {
  delete recognizer;
}

// Result buffers belong to this recognizer until its next decode or close.
extern "C" int cohere_decode(Korean* recognizer, const float* x, int n,
                             const float** scores, const float** edges,
                             const char** result, int* length) noexcept {
  try {
    return recognizer->Decode(x,n,scores,edges,result,length);
  } catch (...) {
    return -7;
  }
}
