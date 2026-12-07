#include <pthread.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

static void call_getppid(int times) {
    for (int i = 0; i < times; i++) {
        syscall(SYS_getppid);
    }
}

static void *thread_main(void *arg) {
    (void)arg;
    call_getppid(10);
    return 0;
}

int main(void) {
    call_getppid(1);
    pthread_t threads[2];
    for (int i = 0; i < 2; i++) {
        pthread_create(&threads[i], 0, thread_main, 0);
    }
    for (int i = 0; i < 2; i++) {
        pthread_join(threads[i], 0);
    }
    for (int i = 0; i < 2; i++) {
        pid_t pid = fork();
        if (pid == 0) {
            call_getppid(5);
            _exit(0);
        }
    }
    for (int i = 0; i < 2; i++) {
        wait(0);
    }
    return 0;
}
