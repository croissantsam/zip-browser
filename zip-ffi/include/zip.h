/*
 * Zip C ABI.
 *
 * This header is the only contract between the Rust engine and the native
 * shell. It mirrors zip-ffi/src/*.rs; change both together and bump
 * ZIP_ABI_VERSION.
 *
 * Ownership:
 *   - Handles come from zip_engine_create / zip_engine_open_page and are
 *     released with zip_engine_destroy / zip_page_close.
 *   - Text is returned in a zip_string. Free each one with zip_string_free
 *     exactly once. zip_version returns static storage: never free it.
 *   - Callback arguments are owned by the callee.
 *
 * Errors: every fallible call returns a zip_status; 0 means success.
 * Threading: handles are single-threaded. Use them from the page's thread.
 */

#ifndef ZIP_ZIP_H
#define ZIP_ZIP_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define ZIP_ABI_VERSION 2u

typedef uint32_t zip_status;

#define ZIP_STATUS_OK 0u
#define ZIP_STATUS_NULL_POINTER 1u
#define ZIP_STATUS_INVALID_UTF8 2u
#define ZIP_STATUS_INVALID_URL 3u
#define ZIP_STATUS_PANIC 4u

typedef struct zip_engine zip_engine;
typedef struct zip_page zip_page;

typedef struct zip_string {
    char *data; /* NUL-terminated UTF-8 */
    size_t len; /* bytes without the terminator */
} zip_string;

typedef void (*zip_url_changed_fn)(void *user_data, zip_string url);

typedef struct zip_callbacks {
    void *user_data;
    zip_url_changed_fn url_changed; /* may be NULL */
} zip_callbacks;

uint32_t zip_abi_version(void);
const char *zip_version(void);

zip_engine *zip_engine_create(void);
void zip_engine_destroy(zip_engine *engine);

/* Opens about:blank when url is NULL. out_status may be NULL. */
zip_page *zip_engine_open_page(zip_engine *engine, const char *url,
                               zip_callbacks callbacks, zip_status *out_status);

void zip_page_close(zip_page *page);
zip_status zip_page_url(const zip_page *page, zip_string *out_url);
zip_status zip_page_title(const zip_page *page, zip_string *out_title);
zip_status zip_page_source(const zip_page *page, zip_string *out_source);
zip_status zip_page_navigate(zip_page *page, const char *url);
zip_status zip_page_go_back(zip_page *page);
zip_status zip_page_go_forward(zip_page *page);
zip_status zip_page_reload(zip_page *page);
bool zip_page_can_go_back(const zip_page *page);
bool zip_page_can_go_forward(const zip_page *page);

void zip_string_free(zip_string string);

#ifdef __cplusplus
}
#endif

#endif /* ZIP_ZIP_H */
