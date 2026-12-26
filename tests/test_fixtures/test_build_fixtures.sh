#!/usr/bin/env bash
# Builds the test programs in test_bin/ and the fake libraries in test_sysfiles/ from the
# files in test_src/.
# Needs gcc, libc6-dev and gcc-multilib (for the 32-bit program) on Ubuntu.
# A file that already exists is never rebuilt, so old checksums stay unchanged when later
# weeks add files.
set -eu
cd "$(dirname "$0")"
mkdir -p test_bin

[ -e test_bin/test_hello_dynamic ] || gcc -O0 -o test_bin/test_hello_dynamic test_src/test_hello.c
[ -e test_bin/test_nolibc_counts ] || gcc -O0 -static -nostdlib -fno-stack-protector -o test_bin/test_nolibc_counts test_src/test_nolibc_counts.c
[ -e test_bin/test_elf32 ] || gcc -m32 -O0 -static -nostdlib -fno-stack-protector -o test_bin/test_elf32 test_src/test_elf32.c
[ -e test_bin/test_isa_known ] || gcc -O0 -static -nostdlib -fno-stack-protector -o test_bin/test_isa_known test_src/test_isa_known.c
[ -e test_bin/test_fork_thread ] || gcc -O0 -pthread -o test_bin/test_fork_thread test_src/test_fork_thread.c
[ -e test_bin/test_two_libs ] || gcc -O0 -Wl,--no-as-needed -o test_bin/test_two_libs test_src/test_two_libs.c -lm

# Derived files: copies or edits of the files above.
[ -e test_bin/test_wrong_machine ] || {
  cp test_bin/test_hello_dynamic test_bin/test_wrong_machine
  printf '\267\000' | dd of=test_bin/test_wrong_machine bs=1 seek=18 conv=notrunc status=none
}
[ -e test_bin/test_not_elf.txt ] || printf 'this is not an ELF file\n' > test_bin/test_not_elf.txt
[ -e test_bin/test_script.sh ] || printf '#!/bin/sh\necho hi\n' > test_bin/test_script.sh
[ -e test_bin/test_truncated ] || head -c 30 test_bin/test_hello_dynamic > test_bin/test_truncated
[ -e test_bin/test_empty ] || : > test_bin/test_empty

# Fake system libraries (Phase 2): directories that pretend to be /lib on two machines,
# one with an older libc (no GLIBC_2.34) and one with a newer libc and a libm.
mkdir -p test_sysfiles/test_lib_old test_sysfiles/test_lib_new
[ -e test_sysfiles/test_lib_old/libc.so.6 ] || gcc -shared -fPIC -Wl,--version-script=test_src/test_fake_libc_old.map -Wl,-soname,libc.so.6 -o test_sysfiles/test_lib_old/libc.so.6 test_src/test_fake_libc.c
[ -e test_sysfiles/test_lib_new/libc.so.6 ] || gcc -shared -fPIC -Wl,--version-script=test_src/test_fake_libc_new.map -Wl,-soname,libc.so.6 -o test_sysfiles/test_lib_new/libc.so.6 test_src/test_fake_libc.c
[ -e test_sysfiles/test_lib_new/libm.so.6 ] || gcc -shared -fPIC -Wl,-soname,libm.so.6 -o test_sysfiles/test_lib_new/libm.so.6 test_src/test_fake_libm.c

sha256sum test_bin/* test_sysfiles/test_lib_*/* > test_checksums.sha256
