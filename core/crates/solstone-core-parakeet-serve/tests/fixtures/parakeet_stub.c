/* SPDX-License-Identifier: AGPL-3.0-only
 * Copyright (c) 2026 sol pbc
 *
 * Minimal C stub implementing the controlled libparakeet ABI v10 surface for
 * process-boundary integration tests.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#ifndef PARAKEET_TEST_ABI
#define PARAKEET_TEST_ABI 10
#endif

static int g_threads = 8;
static char g_load_error[256] = "";
static char g_device_buf[128] = "cpu";

struct parakeet_ctx {
    char last_error[256];
};

static void append_trace(const char* line) {
    const char* path = getenv("STUB_TRACE_FILE");
    if (!path || !*path) {
        return;
    }
    FILE* f = fopen(path, "a");
    if (!f) {
        return;
    }
    fprintf(f, "%s\n", line);
    fflush(f);
    fclose(f);
}

static void sleep_ms_env(const char* env_name) {
    const char* raw = getenv(env_name);
    if (!raw || !*raw) {
        return;
    }
    long ms = strtol(raw, NULL, 10);
    if (ms <= 0) {
        return;
    }
    struct timespec ts;
    ts.tv_sec = ms / 1000;
    ts.tv_nsec = (ms % 1000) * 1000000L;
    nanosleep(&ts, NULL);
}

/* Returns once the file named by `env_name` is gone, so a test decides how long
 * a call takes. */
static void hold_while_file_env(const char* env_name) {
    const char* path = getenv(env_name);
    if (!path || !*path) {
        return;
    }
    struct timespec ts = {0, 2 * 1000000L};
    FILE* f;
    while ((f = fopen(path, "r")) != NULL) {
        fclose(f);
        nanosleep(&ts, NULL);
    }
}

__attribute__((constructor))
static void stub_on_load(void) {
    const char* marker = getenv("STUB_CTOR_MARKER");
    if (!marker || !*marker) {
        return;
    }
    FILE* f = fopen(marker, "w");
    if (f) {
        fputs("loaded\n", f);
        fclose(f);
    }
}

int parakeet_capi_abi_version(void) {
    return PARAKEET_TEST_ABI;
}

const char* parakeet_version(void) {
    return "0.6.1-stub";
}

const char* parakeet_capi_load_error(void) {
    return g_load_error;
}

int parakeet_capi_set_threads(int n_threads) {
    char buf[64];
    snprintf(buf, sizeof(buf), "set_threads:%d", n_threads);
    append_trace(buf);
    const char* forced = getenv("STUB_SET_THREADS_RETURN");
    if (forced && *forced) {
        int val = atoi(forced);
        if (val <= 0) {
            snprintf(g_load_error, sizeof(g_load_error), "forced set_threads error");
        } else {
            g_threads = val;
        }
        return val;
    }
    g_threads = n_threads > 0 ? n_threads : 8;
    return g_threads;
}

int parakeet_capi_get_threads(void) {
    const char* forced = getenv("STUB_GET_THREADS_RETURN");
    int val = (forced && *forced) ? atoi(forced) : g_threads;
    char buf[64];
    snprintf(buf, sizeof(buf), "get_threads:%d", val);
    append_trace(buf);
    return val;
}

const char* parakeet_capi_backend_device(void) {
    const char* dev = getenv("STUB_DEVICE");
    if (!dev) {
        dev = "cpu";
    }
    snprintf(g_device_buf, sizeof(g_device_buf), "%s", dev);
    char buf[160];
    snprintf(buf, sizeof(buf), "device:%s", g_device_buf);
    append_trace(buf);
    return g_device_buf;
}

#ifndef PARAKEET_TEST_OMIT_SHUTDOWN
void parakeet_capi_shutdown_backend(void) {
    append_trace("shutdown_backend");
}
#endif

struct parakeet_ctx* parakeet_capi_load(const char* gguf_path) {
    (void)gguf_path;
    append_trace("load_begin");
    sleep_ms_env("STUB_LOAD_SLEEP_MS");
    hold_while_file_env("STUB_LOAD_HOLD_FILE");
    const char* fail = getenv("STUB_FAIL_LOAD");
    if (fail && strcmp(fail, "1") == 0) {
        snprintf(g_load_error, sizeof(g_load_error), "stub load failure");
        append_trace("load_fail");
        return NULL;
    }
    struct parakeet_ctx* ctx = (struct parakeet_ctx*)calloc(1, sizeof(struct parakeet_ctx));
    append_trace("load_ok");
    return ctx;
}

void parakeet_capi_free(struct parakeet_ctx* ctx) {
    if (!ctx) {
        return;
    }
    append_trace("free");
    free(ctx);
}

const char* parakeet_capi_last_error(struct parakeet_ctx* ctx) {
    return ctx ? ctx->last_error : "";
}

void parakeet_capi_free_string(char* s) {
    free(s);
}

char* parakeet_capi_transcribe_pcm_batch_json(
    struct parakeet_ctx* ctx,
    const float* samples_concat,
    const int* n_samples,
    int n_clips,
    int sample_rate,
    int decoder
) {
    (void)samples_concat;
    (void)sample_rate;
    (void)decoder;
    if (!ctx || !n_samples || n_clips != 1) {
        if (ctx) {
            snprintf(ctx->last_error, sizeof(ctx->last_error), "invalid batch args");
        }
        return NULL;
    }
    char buf[64];
    snprintf(buf, sizeof(buf), "transcribe:%d", n_samples[0]);
    append_trace(buf);
    sleep_ms_env("STUB_TRANSCRIBE_SLEEP_MS");

    /* When STUB_BIG_OUTPUT_ON_LEN matches n_samples[0], emit an oversized valid JSON doc. */
    const char* big_len = getenv("STUB_BIG_OUTPUT_ON_LEN");
    const char* big_bytes_env = getenv("STUB_BIG_OUTPUT_BYTES");
    if (big_bytes_env && *big_bytes_env &&
        (!big_len || !*big_len || atoi(big_len) == n_samples[0])) {
        long pad = strtol(big_bytes_env, NULL, 10);
        if (pad > 0) {
            size_t cap = (size_t)pad + 256;
            char* out = (char*)malloc(cap);
            if (!out) {
                return NULL;
            }
            int head = snprintf(out, cap, "[{\"text\":\"");
            memset(out + head, 'a', (size_t)pad);
            snprintf(
                out + head + pad,
                cap - (size_t)head - (size_t)pad,
                "\",\"frame_sec\":0.08,\"words\":[{\"w\":\"a\",\"start\":0.0,\"end\":0.1,\"conf\":0.9}]}]"
            );
            return out;
        }
    }

    const char* payload =
        "[{\"text\":\"hello world\",\"frame_sec\":0.080000,"
        "\"words\":[{\"w\":\"hello\",\"start\":0.050,\"end\":0.250,\"conf\":0.9500},"
        "{\"w\":\"world\",\"start\":0.300,\"end\":0.550,\"conf\":null}],"
        "\"tokens\":[{\"id\":1,\"t\":0.050,\"conf\":0.9500}]}]";
    size_t len = strlen(payload);
    char* out = (char*)malloc(len + 1);
    if (!out) {
        return NULL;
    }
    memcpy(out, payload, len + 1);
    return out;
}
