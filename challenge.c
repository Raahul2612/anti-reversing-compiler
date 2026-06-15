#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <sys/ptrace.h>
#include <time.h>

static void __anti_debug_check(void) {
    /* ptrace-based detection */
    if (ptrace(PTRACE_TRACEME, 0, 0, 0) == -1) {
        /* Already being traced — debugger detected */
        volatile int __trap = 0;
        int __result = 1 / __trap; /* cause crash */
        (void)__result;
    }

    /* /proc/self/status TracerPid check */
    {
        FILE* f = fopen("/proc/self/status", "r");
        if (f) {
            char line[256];
            while (fgets(line, sizeof(line), f)) {
                if (strncmp(line, "TracerPid:", 10) == 0) {
                    int pid = 0;
                    sscanf(line + 10, "%d", &pid);
                    if (pid != 0) {
                        fclose(f);
                        volatile int __trap = 0;
                        int __result = 1 / __trap;
                        (void)__result;
                    }
                }
            }
            fclose(f);
        }
    }

    /* Timing-based detection */
    {
        clock_t __t1 = clock();
        volatile int __sum = 0;
        int __i;
        for (__i = 0; __i < 10000; __i++) {
            __sum += __i;
        }
        clock_t __t2 = clock();
        double __elapsed = (double)(__t2 - __t1) / CLOCKS_PER_SEC;
        /* Normally < 0.001s; in debugger with breakpoints >> 0.1s */
        if (__elapsed > 0.5) {
            volatile int __trap = 0;
            int __result = 1 / __trap;
            (void)__result;
        }
    }
}

static char* __anti_rev_decrypt(const unsigned char* data, int len, unsigned char key) {
    char* buf = (char*)malloc(len + 1);
    int i;
    for (i = 0; i < len; i++) {
        buf[i] = data[i] ^ key;
    }
    buf[i] = '\0';
    return buf;
}

static const unsigned char __enc_str_0[] = {0x47, 0x75, 0x7c, 0x73, 0x7f, 0x7d, 0x75, 0x3c, 0x30, 0x35, 0x63, 0x31, 0x1a};

static const unsigned char __enc_str_1[] = {0xe1, 0xd7, 0xcd, 0xca, 0x98, 0xd9, 0xdb, 0xdb, 0xdd, 0xcb, 0xcb, 0x98, 0xd0, 0xd9, 0xcb, 0x98, 0xda, 0xdd, 0xdd, 0xd6, 0x98, 0xdf, 0xca, 0xd9, 0xd6, 0xcc, 0xdd, 0xdc, 0x96, 0xb2};

static const unsigned char __enc_str_2[] = {0xca, 0xed, 0xf5, 0xe2, 0xef, 0xea, 0xe7, 0xa3, 0xe8, 0xe6, 0xfa, 0xa3, 0xef, 0xe6, 0xed, 0xe4, 0xf7, 0xeb, 0xad, 0x89};

static const unsigned char __enc_str_3[] = {0xed, 0xc3, 0xdf, 0x86, 0xc7, 0xc5, 0xc5, 0xc3, 0xd6, 0xd2, 0xc3, 0xc2, 0x9c, 0x86, 0x83, 0xd5, 0xac};

static const unsigned char __enc_str_4[] = {0x82, 0xac, 0xb0, 0xe9, 0xbb, 0xac, 0xa3, 0xac, 0xaa, 0xbd, 0xac, 0xad, 0xe7, 0xe9, 0x8a, 0xa1, 0xac, 0xaa, 0xa2, 0xba, 0xbc, 0xa4, 0xf3, 0xe9, 0xec, 0xad, 0xc3};

static const unsigned char __enc_str_5[] = {0xa3, 0x9f, 0x92, 0xd7, 0x87, 0x96, 0x84, 0x84, 0x80, 0x98, 0x85, 0x93, 0xd7, 0x9e, 0x84, 0xcd, 0xd7, 0x84, 0xc4, 0x94, 0x82, 0x85, 0xc4, 0xa8, 0x94, 0xc7, 0x93, 0xc4};

int __process_buffer_2(int __p0, int __p1) {
    int __local_0 = (__p0 + 228);
    int __local_1 = (__p0 ^ 9);
    int __jnk_i;
    for (__jnk_i = 0; (__jnk_i < 5); __jnk_i++) {
        __local_0 = (__local_0 ^ __jnk_i);
    }
    if ((__local_0 > 47623)) {
        __local_0 = (__local_0 * 6);
    } else {
        __local_0 = (__local_0 + 61);
    }
    return __local_0;
}

int __internal_validate_1(int __p0) {
    int __local_0 = (__p0 ^ 207);
    int __local_1 = (__p0 ^ 99);
    int __local_2 = (__p0 + 203);
    int __jnk_i;
    for (__jnk_i = 0; (__jnk_i < 9); __jnk_i++) {
        __local_0 = (__local_0 ^ __jnk_i);
    }
    if ((__local_0 > 43082)) {
        __local_0 = (__local_0 * 8);
    } else {
        __local_0 = (__local_0 + 88);
    }
    return __local_0;
}

static const unsigned char __enc_str_6[] = {0x70, 0x68, 0x2e, 0x62, 0x61, 0x60, 0x67, 0x66, 0x65, 0x32, 0x31, 0x30, 0x37, 0x36, 0x35};

static const unsigned char __enc_str_7[] = {0x63, 0x63, 0x63, 0x7e, 0x0d, 0x3b, 0x3d, 0x2b, 0x2c, 0x3b, 0x7e, 0x1f, 0x2e, 0x2e, 0x32, 0x37, 0x3d, 0x3f, 0x2a, 0x37, 0x31, 0x30, 0x7e, 0x28, 0x6f, 0x70, 0x6e, 0x7e, 0x63, 0x63, 0x63, 0x54};

static const unsigned char __enc_str_8[] = {0xdc, 0xf9, 0xf0, 0xf4, 0xf3};

static const unsigned char __enc_str_9[] = {0xf7, 0xd5, 0xd5, 0xd3, 0xc5, 0xc5, 0x96, 0xd1, 0xc4, 0xd7, 0xd8, 0xc2, 0xd3, 0xd2, 0x97, 0x96, 0xe5, 0xd3, 0xd5, 0xc4, 0xd3, 0xc2, 0x8c, 0x96, 0x93, 0xc5, 0xbc};

static const unsigned char __enc_str_10[] = {0xbd, 0x9f, 0x9f, 0x99, 0x8f, 0x8f, 0xdc, 0x98, 0x99, 0x92, 0x95, 0x99, 0x98, 0xd2, 0xf6};

static const unsigned char __enc_str_11[] = {0x02, 0x20, 0x3d, 0x31, 0x37, 0x21, 0x21, 0x3b, 0x3c, 0x35, 0x72, 0x21, 0x26, 0x37, 0x22, 0x72, 0x77, 0x36, 0x7c, 0x7c, 0x7c, 0x58};

static const unsigned char __enc_str_12[] = {0x66, 0x44, 0x59, 0x51, 0x44, 0x57, 0x5b, 0x16, 0x55, 0x59, 0x5b, 0x46, 0x5a, 0x53, 0x42, 0x53, 0x18, 0x3c};

int compute_checksum(char* data, int len) {
    volatile int __dead_166_0 = 30709;
    int __opq_compute_checksum = rand();
    int sum;
    if ((0 == 1)) {
        volatile int __neverreach_62842 = 338;
    }
    int i;
    int __cff_state = 4338;
    while (1) {
        switch (__cff_state) {
            case 4046:
                for (i = 0; (i < len); i++) {
                    sum = (sum + data[i]);
                    if ((sum > 1000)) {
                        sum = (sum % 256);
                    }
                }
                __cff_state = 6098;
                break;
            case 6098:
                return sum;
                __cff_state = 5603;
                break;
            case 4338:
                sum = 0;
                __cff_state = 4046;
                break;
            case 5603:
                goto __cff_exit;
        }
    }
    __cff_exit: ;
}

void greet_user(char* name) {
    volatile int __dead_715_0 = 38259;
    volatile int __dead_715_1 = 26930;
    int __opq_greet_user = rand();
    if ((0 == 1)) {
        volatile int __neverreach_34233 = 706;
    }
    if (((((7 * (__opq_greet_user * __opq_greet_user)) - 1) % 2) == 0)) {
        printf(__anti_rev_decrypt(__enc_str_0, 13, 16), name);
    } else {
        rand();
    }
    printf(__anti_rev_decrypt(__enc_str_1, 30, 184));
    if ((0 == 1)) {
        volatile int __neverreach_84712 = 983;
    }
}

int validate_key(char* key) {
    volatile int __dead_153_0 = 46419;
    volatile int __dead_153_1 = 61296;
    volatile int __dead_153_2 = 9445;
    int __opq_validate_key = rand();
    int checksum;
    int __cff_state = 2872;
    while (1) {
        switch (__cff_state) {
            case 6290:
                checksum = compute_checksum(key, 8);
                __cff_state = 6494;
                break;
            case 6494:
                if ((checksum == 823)) {
                    printf(__anti_rev_decrypt(__enc_str_3, 17, 166), key);
                    return 1;
                } else {
                    printf(__anti_rev_decrypt(__enc_str_4, 27, 201), checksum);
                    return 0;
                }
                __cff_state = 3080;
                break;
            case 2872:
                if ((strlen(key) != 8)) {
                    printf(__anti_rev_decrypt(__enc_str_2, 20, 131));
                    return 0;
                }
                __cff_state = 6290;
                break;
            case 3080:
                goto __cff_exit;
        }
    }
    __cff_exit: ;
    if ((0 == 1)) {
        volatile int __neverreach_71958 = 652;
    }
}

int __verify_license(char* key) {
    volatile int __dead_575_0 = 24896;
    volatile int __dead_575_1 = 44041;
    int __opq___verify_license = rand();
    unsigned char __license_data[] = {4, 14, 3, 5, 57, 118, 44, 54, 115, 29, 48, 113, 52, 113, 48, 49, 115, 44, 37, 29, 47, 118, 49, 54, 113, 48, 29, 112, 114, 112, 118, 63};
    if ((0 == 1)) {
        volatile int __neverreach_75939 = 471;
    }
    int __ld_len;
    int __ld_i;
    int __cff_state = 6197;
    while (1) {
        switch (__cff_state) {
            case 3480:
                for (__ld_i = 0; (__ld_i < __ld_len); __ld_i++) {
                    if (((__license_data[__ld_i] ^ 66) != key[__ld_i])) {
                        return 0;
                    }
                }
                __cff_state = 6588;
                break;
            case 6588:
                return 1;
                __cff_state = 7417;
                break;
            case 6197:
                __ld_len = 32;
                __cff_state = 3480;
                break;
            case 7417:
                goto __cff_exit;
        }
    }
    if ((0 == 1)) {
        volatile int __neverreach_40644 = 711;
    }
    __cff_exit: ;
}

void __verify_checksum_0(int __p0, int __p1, int __p2) {
    int __local_0 = (__p0 + 73);
    int __local_1 = (__p0 - 239);
    int __local_2 = (__p0 + 249);
    int __jnk_i;
    for (__jnk_i = 0; (__jnk_i < 11); __jnk_i++) {
        __local_0 = (__local_0 ^ __jnk_i);
    }
    if ((__local_0 > 54090)) {
        __local_0 = (__local_0 * 3);
    } else {
        __local_0 = (__local_0 + 24);
    }
    return;
}

int main() {
    volatile int __dead_979_0 = 57922;
    volatile int __dead_979_1 = 54350;
    volatile int __dead_979_2 = 11540;
    __anti_debug_check();
    int __opq_main = rand();
    char* secret_message;
    char* api_key;
    if ((0 == 1)) {
        volatile int __neverreach_83439 = 986;
    }
    int result;
    int counter;
    int __cff_state = 335;
    while (1) {
        switch (__cff_state) {
            case 335:
                secret_message = __anti_rev_decrypt(__enc_str_5, 28, 247);
                api_key = __anti_rev_decrypt(__enc_str_6, 15, 3);
                __cff_state = 8750;
                break;
            case 9626:
                counter = 0;
                __cff_state = 2783;
                break;
            case 8342:
                result = validate_key(api_key);
                __cff_state = 9676;
                break;
            case 2783:
                while ((counter < 5)) {
                    printf(__anti_rev_decrypt(__enc_str_11, 22, 82), counter);
                    counter = (counter + 1);
                }
                __cff_state = 825;
                break;
            case 8750:
                printf(__anti_rev_decrypt(__enc_str_7, 32, 94));
                greet_user(__anti_rev_decrypt(__enc_str_8, 5, 157));
                __cff_state = 8342;
                break;
            case 825:
                printf(__anti_rev_decrypt(__enc_str_12, 18, 54));
                return 0;
                __cff_state = 3159;
                break;
            case 9676:
                if (result) {
                    printf(__anti_rev_decrypt(__enc_str_9, 27, 182), secret_message);
                } else {
                    printf(__anti_rev_decrypt(__enc_str_10, 15, 252));
                }
                __cff_state = 9626;
                break;
            case 3159:
                goto __cff_exit;
        }
    }
    __cff_exit: ;
    if ((0 == 1)) {
        volatile int __neverreach_88199 = 523;
    }
}

