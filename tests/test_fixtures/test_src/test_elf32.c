void _start(void){ __asm__ volatile("mov $1,%eax; xor %ebx,%ebx; int $0x80"); }
