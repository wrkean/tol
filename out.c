#include <stdint.h>
#include <stdbool.h>

int32_t foo(int32_t);
float bar();

int32_t foo(int32_t i) {
    int32_t x = 12;
    int32_t y = x;
    float ba = (bar());
    while (((x != y) + 2)) {
        int32_t x = 23;
    }
}

float bar() {
    int32_t fo = (foo(5));
}

