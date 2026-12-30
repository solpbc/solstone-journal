// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Minimal C/C++ bridge for solstone-speech-worker:
// 1. Dynamically loads ONLY the verified private ONNX Runtime library path via
//    dlopen(RTLD_NOW | RTLD_LOCAL) (Unix) or LoadLibraryExW with restricted
//    directory search (Windows).
// 2. Supplies OrtGetApiBase() to sherpa-onnx static objects compiled with
//    -DORT_API_MANUAL_INIT so ORT is never touched before main().
// 3. Initializes Ort::InitApi(...) and immediately disables ORT telemetry on
//    the process OrtEnv before any recognizer session is created.
// 4. Exposes a small, stable flat C ABI to Rust without binding sherpa's nested
//    config structs across FFI.

#ifndef ORT_API_MANUAL_INIT
#define ORT_API_MANUAL_INIT
#endif
#include "onnxruntime_cxx_api.h"
#include "sherpa-onnx/c-api/c-api.h"
#include "sherpa-onnx/csrc/session.h"

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <exception>
#include <memory>
#include <mutex>
#include <string>
#include <unordered_map>
#include <vector>

#if defined(_WIN32)
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <dlfcn.h>
#if defined(__APPLE__)
#include <sys/sysctl.h>
#include <sys/types.h>
#else
#include <unistd.h>
#endif
#endif

namespace {

using OrtGetApiBaseFn = const OrtApiBase *(ORT_API_CALL *)(void);

constexpr int32_t kRequiredSampleRateHz = 16000;
constexpr int32_t kMinThreads = 1;
constexpr int32_t kMaxThreads = 64;
constexpr int32_t kMaxDecodeSamples = 480000;
constexpr int32_t kMaxOmnilingualDecodeSamples = 160000;

std::mutex g_init_mu;
bool g_ort_ready = false;
const OrtApiBase *g_ort_api_base = nullptr;
const OrtApi *g_ort_api = nullptr;
OrtEnv *g_ort_env = nullptr;
std::string g_ort_version;
thread_local std::string g_last_error;

struct RecognizerDeleter {
  void operator()(const SherpaOnnxOfflineRecognizer *rec) const noexcept {
    if (rec) {
      SherpaOnnxDestroyOfflineRecognizer(rec);
    }
  }
};
using RecognizerPtr =
    std::unique_ptr<const SherpaOnnxOfflineRecognizer, RecognizerDeleter>;

struct StreamDeleter {
  void operator()(const SherpaOnnxOfflineStream *stream) const noexcept {
    if (stream) {
      SherpaOnnxDestroyOfflineStream(stream);
    }
  }
};
using StreamPtr = std::unique_ptr<const SherpaOnnxOfflineStream, StreamDeleter>;

struct ResultDeleter {
  void operator()(const SherpaOnnxOfflineRecognizerResult *res) const noexcept {
    if (res) {
      SherpaOnnxDestroyOfflineRecognizerResult(res);
    }
  }
};
using ResultPtr =
    std::unique_ptr<const SherpaOnnxOfflineRecognizerResult, ResultDeleter>;

void set_error(const std::string &msg) {
  g_last_error = msg;
}

#if defined(_WIN32)
std::wstring utf8_to_wide(const char *s) {
  if (!s || !*s) return {};
  int needed = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, s, -1, nullptr, 0);
  if (needed <= 0) return {};
  std::wstring out(static_cast<size_t>(needed - 1), L'\0');
  if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, s, -1, out.data(), needed) <= 0) {
    return {};
  }
  return out;
}
#endif

}  // namespace

extern "C" {

// Satisfies sherpa-onnx/csrc/version.cc and any internal OrtGetApiBase() reference
// without linking directly against libonnxruntime at ELF/Mach-O/PE load time.
const OrtApiBase *ORT_API_CALL OrtGetApiBase(void) NO_EXCEPTION {
  return g_ort_api_base;
}

const char *solstone_speech_last_error(void) {
  return g_last_error.c_str();
}

void solstone_speech_set_error(const char *msg) {
  set_error(msg ? msg : "unknown error");
}

// Inline sherpa-onnx CPU SessionOptions provider strings parsed by
// sherpa_onnx::SplitProviderAndConfig (patches/ort-session-options.patch).
// Balanced disables memory pattern and thread spinning while preserving the CPU
// memory arena and prepacking; LowRam additionally disables the CPU arena and
// weight prepacking for <= 8 GiB hosts. KleidiAI remains enabled on ARM64.
const char *solstone_cpu_provider_spec(int32_t low_ram) {
  if (low_ram != 0) {
    return "cpu;InterOpNumThreads=1;EnableMemPattern=0;EnableCpuMemArena=0;"
           "SessionConfig.session.disable_prepacking=1;"
           "SessionConfig.session.intra_op.allow_spinning=0;"
           "SessionConfig.session.inter_op.allow_spinning=0;"
           "SessionConfig.session.set_denormal_as_zero=1";
  }
  return "cpu;InterOpNumThreads=1;EnableMemPattern=0;"
         "SessionConfig.session.intra_op.allow_spinning=0;"
         "SessionConfig.session.inter_op.allow_spinning=0;"
         "SessionConfig.session.set_denormal_as_zero=1";
}

uint64_t solstone_speech_host_total_memory_bytes(void) {
#if defined(_WIN32)
  MEMORYSTATUSEX status;
  std::memset(&status, 0, sizeof(status));
  status.dwLength = sizeof(status);
  if (!GlobalMemoryStatusEx(&status)) {
    return 0;
  }
  return static_cast<uint64_t>(status.ullTotalPhys);
#elif defined(__APPLE__)
  uint64_t memsize = 0;
  size_t len = sizeof(memsize);
  if (sysctlbyname("hw.memsize", &memsize, &len, nullptr, 0) != 0 ||
      len != sizeof(memsize)) {
    return 0;
  }
  return memsize;
#else
  long pages = sysconf(_SC_PHYS_PAGES);
  long page_size = sysconf(_SC_PAGESIZE);
  if (pages <= 0 || page_size <= 0) {
    return 0;
  }
  return static_cast<uint64_t>(pages) * static_cast<uint64_t>(page_size);
#endif
}

const char *solstone_speech_sherpa_version(void) {
  return SherpaOnnxGetVersionStr();
}

const char *solstone_speech_ort_version(void) {
  return g_ort_version.c_str();
}

int32_t solstone_speech_init_ort(const char *ort_library_path) {
  std::lock_guard<std::mutex> lock(g_init_mu);
  if (g_ort_ready) {
    return 0;
  }
  if (!ort_library_path || !*ort_library_path) {
    set_error("empty ORT library path");
    return -1;
  }

  OrtGetApiBaseFn get_api_base = nullptr;

#if defined(_WIN32)
  // Restrict default DLL search to System32, then load ONLY the verified
  // private ORT DLL with LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | SYSTEM32.
  SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
  std::wstring wide_path = utf8_to_wide(ort_library_path);
  if (wide_path.empty()) {
    set_error("invalid UTF-8 ORT library path");
    return -2;
  }
  for (wchar_t &ch : wide_path) {
    if (ch == L'/') {
      ch = L'\\';
    }
  }
  HMODULE handle = LoadLibraryExW(
      wide_path.c_str(),
      nullptr,
      LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
  if (!handle) {
    DWORD err = GetLastError();
    set_error("LoadLibraryExW failed with error " + std::to_string(err));
    return -3;
  }
  get_api_base = reinterpret_cast<OrtGetApiBaseFn>(
      GetProcAddress(handle, "OrtGetApiBase"));
  if (!get_api_base) {
    FreeLibrary(handle);
    set_error("GetProcAddress(OrtGetApiBase) failed");
    return -4;
  }
#else
  dlerror();
  void *handle = dlopen(ort_library_path, RTLD_NOW | RTLD_LOCAL);
  if (!handle) {
    const char *err = dlerror();
    set_error(std::string("dlopen failed: ") + (err ? err : "unknown"));
    return -3;
  }
  dlerror();
  get_api_base = reinterpret_cast<OrtGetApiBaseFn>(
      dlsym(handle, "OrtGetApiBase"));
  if (!get_api_base) {
    const char *err = dlerror();
    set_error(std::string("dlsym(OrtGetApiBase) failed: ") + (err ? err : "unknown"));
    dlclose(handle);
    return -4;
  }
#endif

  const OrtApiBase *base = get_api_base();
  if (!base || !base->GetApi || !base->GetVersionString) {
#if defined(_WIN32)
    FreeLibrary(handle);
#else
    dlclose(handle);
#endif
    set_error("OrtGetApiBase returned invalid table");
    return -5;
  }

  const OrtApi *api = base->GetApi(ORT_API_VERSION);
  if (!api) {
#if defined(_WIN32)
    FreeLibrary(handle);
#else
    dlclose(handle);
#endif
    set_error("ONNX Runtime does not support compiled ORT_API_VERSION " +
              std::to_string(ORT_API_VERSION));
    return -6;
  }

  OrtEnv *env = nullptr;
  // Create process-lifetime OrtEnv and immediately disable telemetry before
  // publishing globals or constructing any sherpa-onnx recognizer handle.
  OrtStatus *st = api->CreateEnv(
      ORT_LOGGING_LEVEL_ERROR, "solstone-speech-worker", &env);
  if (st != nullptr) {
    const char *msg = api->GetErrorMessage(st);
    set_error(std::string("CreateEnv failed: ") + (msg ? msg : "unknown"));
    api->ReleaseStatus(st);
    return -7;
  }

  st = api->DisableTelemetryEvents(env);
  if (st != nullptr) {
    const char *msg = api->GetErrorMessage(st);
    set_error(std::string("DisableTelemetryEvents failed: ") + (msg ? msg : "unknown"));
    api->ReleaseStatus(st);
    api->ReleaseEnv(env);
    return -8;
  }

  g_ort_api_base = base;
  g_ort_api = api;
  g_ort_env = env;
  Ort::InitApi(api);

  const char *ver = base->GetVersionString();
  g_ort_version = ver ? ver : "";

  // Link-time and startup verification that sherpa-onnx carries the inline
  // CPU SessionOptions parser (patches/ort-session-options.patch).
  {
    std::string parsed_provider;
    std::unordered_map<std::string, std::string> parsed_cfg;
    sherpa_onnx::SplitProviderAndConfig(
        solstone_cpu_provider_spec(0), parsed_provider, parsed_cfg);
    if (parsed_provider != "cpu" ||
        parsed_cfg.find("EnableMemPattern") == parsed_cfg.end() ||
        parsed_cfg.find("InterOpNumThreads") == parsed_cfg.end()) {
      set_error("sherpa-onnx inline CPU session options parser check failed");
      return -9;
    }
  }

  g_ort_ready = true;
  return 0;
}

struct SolstoneRecognizerHandle {
  const SherpaOnnxOfflineRecognizer *recognizer;
  int32_t max_decode_samples;
};

SolstoneRecognizerHandle *solstone_speech_open_nemo_ctc(
    const char *model_path,
    const char *tokens_path,
    int32_t num_threads,
    int32_t sample_rate,
    int32_t low_ram) {
  if (!g_ort_ready) {
    set_error("ORT runtime not initialized");
    return nullptr;
  }
  if (!model_path || !*model_path || !tokens_path || !*tokens_path) {
    set_error("null or empty model_path or tokens_path");
    return nullptr;
  }
  if (num_threads < kMinThreads || num_threads > kMaxThreads) {
    set_error("num_threads out of bounds");
    return nullptr;
  }
  if (sample_rate != kRequiredSampleRateHz) {
    set_error("unsupported sample_rate");
    return nullptr;
  }
  try {
    SherpaOnnxOfflineRecognizerConfig cfg;
    std::memset(&cfg, 0, sizeof(cfg));
    cfg.feat_config.sample_rate = sample_rate;
    cfg.feat_config.feature_dim = 80;
    cfg.model_config.nemo_ctc.model = model_path;
    cfg.model_config.tokens = tokens_path;
    cfg.model_config.num_threads = num_threads;
    cfg.model_config.debug = 0;
    cfg.model_config.provider = solstone_cpu_provider_spec(low_ram);
    cfg.decoding_method = "greedy_search";

    RecognizerPtr rec(SherpaOnnxCreateOfflineRecognizer(&cfg));
    if (!rec) {
      set_error("SherpaOnnxCreateOfflineRecognizer returned null");
      return nullptr;
    }
    // Defense in depth: re-assert telemetry disabled after recognizer init.
    if (g_ort_api && g_ort_env) {
      OrtStatus *st = g_ort_api->DisableTelemetryEvents(g_ort_env);
      if (st != nullptr) {
        g_ort_api->ReleaseStatus(st);
      }
    }
    auto *handle = new SolstoneRecognizerHandle{rec.get(), kMaxDecodeSamples};
    rec.release();
    return handle;
  } catch (const std::exception &e) {
    set_error(std::string("open_nemo_ctc exception: ") + e.what());
    return nullptr;
  } catch (...) {
    set_error("open_nemo_ctc unknown C++ exception");
    return nullptr;
  }
}

SolstoneRecognizerHandle *solstone_speech_open_omnilingual_ctc(
    const char *model_path,
    const char *tokens_path,
    int32_t num_threads,
    int32_t sample_rate,
    int32_t low_ram) {
  if (!g_ort_ready) {
    set_error("ORT runtime not initialized");
    return nullptr;
  }
  if (!model_path || !*model_path || !tokens_path || !*tokens_path) {
    set_error("null or empty model_path or tokens_path");
    return nullptr;
  }
  if (num_threads < kMinThreads || num_threads > kMaxThreads) {
    set_error("num_threads out of bounds");
    return nullptr;
  }
  if (sample_rate != kRequiredSampleRateHz) {
    set_error("unsupported sample_rate");
    return nullptr;
  }
  try {
    SherpaOnnxOfflineRecognizerConfig cfg;
    std::memset(&cfg, 0, sizeof(cfg));
    cfg.feat_config.sample_rate = sample_rate;
    cfg.model_config.omnilingual.model = model_path;
    cfg.model_config.tokens = tokens_path;
    cfg.model_config.num_threads = num_threads;
    cfg.model_config.debug = 0;
    cfg.model_config.provider = solstone_cpu_provider_spec(low_ram);
    cfg.decoding_method = "greedy_search";

    RecognizerPtr rec(SherpaOnnxCreateOfflineRecognizer(&cfg));
    if (!rec) {
      set_error("SherpaOnnxCreateOfflineRecognizer returned null");
      return nullptr;
    }
    // Defense in depth: re-assert telemetry disabled after recognizer init.
    if (g_ort_api && g_ort_env) {
      OrtStatus *st = g_ort_api->DisableTelemetryEvents(g_ort_env);
      if (st != nullptr) {
        g_ort_api->ReleaseStatus(st);
      }
    }
    auto *handle = new SolstoneRecognizerHandle{rec.get(), kMaxOmnilingualDecodeSamples};
    rec.release();
    return handle;
  } catch (const std::exception &e) {
    set_error(std::string("open_omnilingual_ctc exception: ") + e.what());
    return nullptr;
  } catch (...) {
    set_error("open_omnilingual_ctc unknown C++ exception");
    return nullptr;
  }
}

SolstoneRecognizerHandle *solstone_speech_open_transducer(
    const char *encoder_path,
    const char *decoder_path,
    const char *joiner_path,
    const char *tokens_path,
    const char *model_type,
    int32_t num_threads,
    int32_t sample_rate,
    int32_t low_ram) {
  if (!g_ort_ready) {
    set_error("ORT runtime not initialized");
    return nullptr;
  }
  if (!encoder_path || !*encoder_path || !decoder_path || !*decoder_path ||
      !joiner_path || !*joiner_path || !tokens_path || !*tokens_path ||
      !model_type || !*model_type) {
    set_error("null or empty transducer model path or model_type");
    return nullptr;
  }
  if (num_threads < kMinThreads || num_threads > kMaxThreads) {
    set_error("num_threads out of bounds");
    return nullptr;
  }
  if (sample_rate != kRequiredSampleRateHz) {
    set_error("unsupported sample_rate");
    return nullptr;
  }
  if (std::strcmp(model_type, "nemo_transducer") != 0 &&
      std::strcmp(model_type, "transducer") != 0) {
    set_error(std::string("unsupported transducer model_type: ") + model_type);
    return nullptr;
  }
  try {
    SherpaOnnxOfflineRecognizerConfig cfg;
    std::memset(&cfg, 0, sizeof(cfg));
    cfg.feat_config.sample_rate = sample_rate;
    cfg.feat_config.feature_dim = 80;
    cfg.model_config.transducer.encoder = encoder_path;
    cfg.model_config.transducer.decoder = decoder_path;
    cfg.model_config.transducer.joiner = joiner_path;
    cfg.model_config.tokens = tokens_path;
    cfg.model_config.model_type = model_type;
    cfg.model_config.num_threads = num_threads;
    cfg.model_config.debug = 0;
    cfg.model_config.provider = solstone_cpu_provider_spec(low_ram);
    cfg.decoding_method = "greedy_search";

    RecognizerPtr rec(SherpaOnnxCreateOfflineRecognizer(&cfg));
    if (!rec) {
      set_error("SherpaOnnxCreateOfflineRecognizer returned null");
      return nullptr;
    }
    // Defense in depth: re-assert telemetry disabled after recognizer init.
    if (g_ort_api && g_ort_env) {
      OrtStatus *st = g_ort_api->DisableTelemetryEvents(g_ort_env);
      if (st != nullptr) {
        g_ort_api->ReleaseStatus(st);
      }
    }
    auto *handle = new SolstoneRecognizerHandle{rec.get(), kMaxDecodeSamples};
    rec.release();
    return handle;
  } catch (const std::exception &e) {
    set_error(std::string("open_transducer exception: ") + e.what());
    return nullptr;
  } catch (...) {
    set_error("open_transducer unknown C++ exception");
    return nullptr;
  }
}

void solstone_speech_close(SolstoneRecognizerHandle *handle) {
  if (!handle) return;
  if (handle->recognizer) {
    SherpaOnnxDestroyOfflineRecognizer(handle->recognizer);
  }
  delete handle;
}

struct SolstoneDecodeResult {
  const char *text;
  int32_t token_count;
  const char *const *tokens;
  const float *timestamps;
  const float *durations;
  const SherpaOnnxOfflineRecognizerResult *raw;
};

SolstoneDecodeResult *solstone_speech_decode(
    SolstoneRecognizerHandle *handle,
    int32_t sample_rate,
    const float *samples,
    int32_t n_samples) {
  if (!handle || !handle->recognizer || !samples ||
      sample_rate != kRequiredSampleRateHz ||
      handle->max_decode_samples <= 0 ||
      handle->max_decode_samples > kMaxDecodeSamples ||
      n_samples <= 0 || n_samples > handle->max_decode_samples) {
    set_error("invalid decode arguments");
    return nullptr;
  }
  try {
    StreamPtr stream(SherpaOnnxCreateOfflineStream(handle->recognizer));
    if (!stream) {
      set_error("SherpaOnnxCreateOfflineStream returned null");
      return nullptr;
    }
    SherpaOnnxAcceptWaveformOffline(stream.get(), sample_rate, samples, n_samples);
    SherpaOnnxDecodeOfflineStream(handle->recognizer, stream.get());
    ResultPtr raw(SherpaOnnxGetOfflineStreamResult(stream.get()));
    stream.reset();
    if (!raw) {
      set_error("SherpaOnnxGetOfflineStreamResult returned null");
      return nullptr;
    }
    auto *out = new SolstoneDecodeResult;
    out->text = raw->text ? raw->text : "";
    out->token_count = raw->count;
    out->tokens = raw->tokens_arr;
    out->timestamps = raw->timestamps;
    out->durations = raw->durations;
    out->raw = raw.release();
    return out;
  } catch (const std::exception &e) {
    set_error(std::string("decode exception: ") + e.what());
    return nullptr;
  } catch (...) {
    set_error("decode unknown C++ exception");
    return nullptr;
  }
}

void solstone_speech_free_result(SolstoneDecodeResult *res) {
  if (!res) return;
  if (res->raw) {
    SherpaOnnxDestroyOfflineRecognizerResult(res->raw);
  }
  delete res;
}

}  // extern "C"
