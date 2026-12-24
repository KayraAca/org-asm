#include <stdio.h>
#include <string.h>
#include "org.h"

static void host(uint64_t code, uint64_t data, void *user) {
    (void)user;
    if (code == 1) printf("%lld\n", (long long)data);
}

int main(void) {
    static uint8_t memory[64 * 1024];
    const uint32_t program[] = {
        0x00050102, 0x00012201, 0xFFFF1102,
        0xFFFD0104, 0x00010205, 0x00000005,
    };
    memcpy(memory, program, sizeof program);

    OrgVm *vm = org_create(memory, sizeof memory, host, NULL);
    OrgStop stop = org_run(vm, 1000);
    printf("kind = %u, r2 = %llu\n", stop.kind,
           (unsigned long long)org_get_reg(vm, 2));
    org_destroy(vm);
    return 0;
}