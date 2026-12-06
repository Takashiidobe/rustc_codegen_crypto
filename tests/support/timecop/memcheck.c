#include <stddef.h>
#include <valgrind/memcheck.h>

void timecop_secret(void *ptr, size_t len) {
    VALGRIND_MAKE_MEM_UNDEFINED(ptr, len);
}

void timecop_public(void *ptr, size_t len) {
    VALGRIND_MAKE_MEM_DEFINED(ptr, len);
}
