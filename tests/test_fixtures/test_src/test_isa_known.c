__attribute__((noinline)) int use_popcnt(unsigned x){ int r; __asm__ volatile("popcnt %1,%0":"=r"(r):"r"(x)); return r; }
__attribute__((noinline)) void use_avx2(void){ __asm__ volatile("vpaddd %%ymm0,%%ymm1,%%ymm2":::"xmm2"); }
__attribute__((noinline)) void use_ssse3(void){ __asm__ volatile("pshufb %%xmm0,%%xmm1":::"xmm1"); }
void _start(void){ use_popcnt(3); use_avx2(); use_ssse3(); __asm__ volatile("mov $231,%eax; xor %edi,%edi; syscall"); }
