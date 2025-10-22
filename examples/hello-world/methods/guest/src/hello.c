#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

uint64_t env_read();

void env_commit(uint64_t data);

uint64_t checked_mul(uint64_t a, uint64_t b);

void panic(const char *ptr);

void hello() {
  // Load the first number from the host
  uint64_t a = env_read();
  // Load the second number from the host
  uint64_t b = env_read();
  // Verify that neither of them are 1 (i.e. nontrivial factors)
  if(a == 1 || b == 1) {
    panic("Trivial factors");
  }
  // Compute the product while being careful with integer overflow
  uint64_t product = checked_mul(a, b) + 1;
  env_commit(product);
}
