/*
 * FFI helpers for calls Rust cannot make on its own.
 *
 * `cui_log_appendv` takes a C `va_list`, which stable Rust cannot build. This
 * wrapper passes its own varargs straight through, so Rust calls it exactly
 * like `cui_log_append`: a format and the values it reads.
 */

#include <stdarg.h>

#include "cui/cui.h"

void ryuko_log_appendv(cui_log_buffer *buf, int level, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    cui_log_appendv(buf, (cui_log_level)level, fmt, ap);
    va_end(ap);
}
