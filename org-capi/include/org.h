#pragma once
#include <stddef.h>
#include <stdint.h>

typedef struct OrgVm OrgVm;
typedef void (*OrgHostFn)(uint64_t code, uint64_t data, void *user);

typedef struct {
    uint32_t kind;  /* 0 = halted, 1 = step limit, 2 = fault */
    uint32_t fault; /* 1 = bad address, 2 = misaligned, 3 = bad opcode */
    uint64_t pc;
    uint64_t value;
} OrgStop;

OrgVm   *org_create(uint8_t *mem, size_t len, OrgHostFn host, void *user);
void     org_destroy(OrgVm *vm);
OrgStop  org_run(OrgVm *vm, uint64_t max_steps);
uint64_t org_get_reg(const OrgVm *vm, uint32_t r);
void     org_set_reg(OrgVm *vm, uint32_t r, uint64_t value);
uint64_t org_get_pc(const OrgVm *vm);
void     org_set_pc(OrgVm *vm, uint64_t pc);