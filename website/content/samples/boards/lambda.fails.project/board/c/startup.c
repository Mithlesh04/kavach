/* The start of a Kavach program on QEMU's lm3s6965evb (spec 10.19):
   the vector table, the reset handler, and the two functions Kavach's
   board runtime calls. */

#include <stddef.h>
#include <stdint.h>

extern uint32_t _sidata, _sdata, _edata, _sbss, _ebss, _stack_top;
extern void kv_start(void);
void kv_board_halt(int32_t code);
void kv_board_write(const uint8_t *bytes, size_t len);

/* UART0, which QEMU connects to its standard output. */
#define UART0_DR (*(volatile uint32_t *)0x4000C000)
#define UART0_CR (*(volatile uint32_t *)0x4000C030)

void kv_reset(void) {
    uint32_t *from = &_sidata;
    for (uint32_t *to = &_sdata; to < &_edata;) {
        *to++ = *from++;
    }
    for (uint32_t *to = &_sbss; to < &_ebss;) {
        *to++ = 0;
    }
    UART0_CR = 0x301; /* on, sending and receiving */
    kv_start();
    kv_board_halt(0);
}

/* A fault the processor raises: a bug, or memory the program may not touch. */
void kv_fault(void) {
    static const char text[] = "panic: the processor stopped the program (a fault)\n";
    kv_board_write((const uint8_t *)text, sizeof text - 1);
    kv_board_halt(101);
}

__attribute__((section(".vectors"), used)) void (*const kv_vectors[16])(void) = {
    (void (*)(void))&_stack_top, kv_reset, kv_fault, kv_fault, kv_fault, kv_fault, kv_fault,
    0, 0, 0, 0, kv_fault, kv_fault, 0, kv_fault, kv_fault,
};

void kv_board_write(const uint8_t *bytes, size_t len) {
    for (size_t i = 0; i < len; i++) {
        UART0_DR = bytes[i];
    }
}

/* Semihosting's SYS_EXIT_EXTENDED: QEMU ends with `code`. */
void kv_board_halt(int32_t code) {
    static volatile uint32_t block[2];
    block[0] = 0x20026; /* ADP_Stopped_ApplicationExit */
    block[1] = (uint32_t)code;
    register uint32_t r0 __asm__("r0") = 0x20;
    register volatile uint32_t *r1 __asm__("r1") = block;
    __asm__ volatile("bkpt 0xAB" : : "r"(r0), "r"(r1) : "memory");
    for (;;) {
    }
}
