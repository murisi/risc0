#define C_EMBEDDED

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <assert.h>
#include <setjmp.h>
#include <signal.h>
#include <sys/resource.h>
#include "fact.c"

uint64_t env_read();

void env_commit(uint64_t data);

uint64_t checked_mul(uint64_t a, uint64_t b);

void panic(const char *ptr);

int _gettimeofday (struct timeval *__p, void *__tz) {
  return -1;
}

int	getrusage (int, struct rusage*) {
  return -1;
}

#define SBRK_MAX_HEAP 64*1024*1024
unsigned char sbrk_heap[SBRK_MAX_HEAP];
ptrdiff_t sbrk_bkrp = 0;

void *  _sbrk (ptrdiff_t __incr) {
  ptrdiff_t free = sbrk_bkrp;
  sbrk_bkrp += __incr;
  if(sbrk_bkrp > SBRK_MAX_HEAP) {
    return NULL;
  }
  return &sbrk_heap[free];
}

void hello() {
    //CHICKEN_parse_command_line(argc, argv, &heap, &stack, &symbols);
    //CHICKEN_initialize(heap, stack, symbols, C_toplevel);
    CHICKEN_run(C_toplevel);
    C_word *ptr = C_alloc(C_SIZEOF_LIST(1));
    C_word args = C_list(&ptr, 1, C_fix(5));
    C_word result;
    C_word fact = C_SCHEME_UNDEFINED;
    int64_t status = CHICKEN_eval_string("fact", &fact);
    //assert(status);
    status = CHICKEN_apply(fact, args, &result);
    //assert(status);
  // Load the first number from the host
  uint64_t a = env_read();
  // Load the second number from the host
  uint64_t b = env_read();
  // Verify that neither of them are 1 (i.e. nontrivial factors)
  if(a == 1 || b == 1) {
    panic("Trivial factors");
  }
  // Compute the product while being careful with integer overflow
  uint64_t product = C_unfix(result);
  env_commit(product);
}
