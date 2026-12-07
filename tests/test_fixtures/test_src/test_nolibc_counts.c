static long sc(long n, long a, long b, long c){ long r; __asm__ volatile("syscall":"=a"(r):"a"(n),"D"(a),"S"(b),"d"(c):"rcx","r11","memory"); return r; }
void _start(void){
  const char msg[] = "x\n";
  sc(39,0,0,0); sc(39,0,0,0); sc(39,0,0,0);      /* getpid x3 */
  sc(1,1,(long)msg,2); sc(1,1,(long)msg,2);      /* write x2 */
  sc(3,-1,0,0);                                  /* close(-1) -> EBADF */
  sc(231,0,0,0);                                 /* exit_group */
  for(;;){}
}
