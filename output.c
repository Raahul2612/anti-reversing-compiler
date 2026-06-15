#include <stdio.h>
#include <string.h>
#include <stdlib.h>

void __encrypt_block_1(int __p0) {
    int __local_0 = (__p0 * 247);
    int __local_1 = (__p0 + 56);
    int __local_2 = (__p0 + 216);
    int __jnk_i;
    for (__jnk_i = 0; (__jnk_i < 6); __jnk_i++) {
        __local_0 = (__local_0 ^ __jnk_i);
    }
    if ((__local_0 > 79321)) {
        __local_0 = (__local_0 * 6);
    } else {
        __local_0 = (__local_0 + 16);
    }
    return;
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

static const unsigned char __enc_str_0[] = {0xe3, 0xd1, 0xd8, 0xd7, 0xdb, 0xd9, 0xd1, 0x98, 0x94, 0x91, 0xc7, 0x95, 0xbe};

static const unsigned char __enc_str_1[] = {0x64, 0x52, 0x48, 0x4f, 0x1d, 0x5c, 0x5e, 0x5e, 0x58, 0x4e, 0x4e, 0x1d, 0x55, 0x5c, 0x4e, 0x1d, 0x5f, 0x58, 0x58, 0x53, 0x1d, 0x5a, 0x4f, 0x5c, 0x53, 0x49, 0x58, 0x59, 0x13, 0x37};

static const unsigned char __enc_str_2[] = {0x45, 0x62, 0x7a, 0x6d, 0x60, 0x65, 0x68, 0x2c, 0x67, 0x69, 0x75, 0x2c, 0x60, 0x69, 0x62, 0x6b, 0x78, 0x64, 0x22, 0x06};

static const unsigned char __enc_str_3[] = {0xa0, 0x8e, 0x92, 0xcb, 0x8a, 0x88, 0x88, 0x8e, 0x9b, 0x9f, 0x8e, 0x8f, 0xd1, 0xcb, 0xce, 0x98, 0xe1};

static const unsigned char __enc_str_4[] = {0x21, 0x0f, 0x13, 0x4a, 0x18, 0x0f, 0x00, 0x0f, 0x09, 0x1e, 0x0f, 0x0e, 0x44, 0x4a, 0x29, 0x02, 0x0f, 0x09, 0x01, 0x19, 0x1f, 0x07, 0x50, 0x4a, 0x4f, 0x0e, 0x60};

static const unsigned char __enc_str_5[] = {0x17, 0x2b, 0x26, 0x63, 0x33, 0x22, 0x30, 0x30, 0x34, 0x2c, 0x31, 0x27, 0x63, 0x2a, 0x30, 0x79, 0x63, 0x30, 0x70, 0x20, 0x36, 0x31, 0x70, 0x1c, 0x20, 0x73, 0x27, 0x70};

static const unsigned char __enc_str_6[] = {0x33, 0x2b, 0x6d, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76};

int __check_integrity_0(int __p0, int __p1) {
    int __local_0 = (__p0 * 241);
    int __local_1 = (__p0 * 208);
    int __jnk_i;
    for (__jnk_i = 0; (__jnk_i < 8); __jnk_i++) {
        __local_0 = (__local_0 ^ __jnk_i);
    }
    if ((__local_0 > 48572)) {
        __local_0 = (__local_0 * 2);
    } else {
        __local_0 = (__local_0 + 16);
    }
    return __local_0;
}

static const unsigned char __enc_str_7[] = {0xeb, 0xeb, 0xeb, 0xf6, 0x85, 0xb3, 0xb5, 0xa3, 0xa4, 0xb3, 0xf6, 0x97, 0xa6, 0xa6, 0xba, 0xbf, 0xb5, 0xb7, 0xa2, 0xbf, 0xb9, 0xb8, 0xf6, 0xa0, 0xe7, 0xf8, 0xe6, 0xf6, 0xeb, 0xeb, 0xeb, 0xdc};

static const unsigned char __enc_str_8[] = {0x1a, 0x3f, 0x36, 0x32, 0x35};

static const unsigned char __enc_str_9[] = {0x25, 0x07, 0x07, 0x01, 0x17, 0x17, 0x44, 0x03, 0x16, 0x05, 0x0a, 0x10, 0x01, 0x00, 0x45, 0x44, 0x37, 0x01, 0x07, 0x16, 0x01, 0x10, 0x5e, 0x44, 0x41, 0x17, 0x6e};

static const unsigned char __enc_str_10[] = {0xfe, 0xdc, 0xdc, 0xda, 0xcc, 0xcc, 0x9f, 0xdb, 0xda, 0xd1, 0xd6, 0xda, 0xdb, 0x91, 0xb5};

static const unsigned char __enc_str_11[] = {0x98, 0xba, 0xa7, 0xab, 0xad, 0xbb, 0xbb, 0xa1, 0xa6, 0xaf, 0xe8, 0xbb, 0xbc, 0xad, 0xb8, 0xe8, 0xed, 0xac, 0xe6, 0xe6, 0xe6, 0xc2};

static const unsigned char __enc_str_12[] = {0x7e, 0x5c, 0x41, 0x49, 0x5c, 0x4f, 0x43, 0x0e, 0x4d, 0x41, 0x43, 0x5e, 0x42, 0x4b, 0x5a, 0x4b, 0x00, 0x24};

int compute_checksum(char* data, int len) {
    volatile int __dead_292_0 = 425;
    int __opq_compute_checksum = rand();
    int sum;
    int i;
    if ((0 == 1)) {
        volatile int __neverreach_58336 = 437;
    }
    int __cff_state = 8972;
    while (1) {
        switch (__cff_state) {
            case 9333:
                return sum;
                __cff_state = 6325;
                break;
            case 8972:
                sum = 0;
                __cff_state = 5560;
                break;
            case 5560:
                for (i = 0; (i < len); i++) {
                    sum = (sum + data[i]);
                    if ((sum > 1000)) {
                        sum = (sum % 256);
                    }
                }
                __cff_state = 9333;
                break;
            case 6325:
                goto __cff_exit;
        }
    }
    if ((0 == 1)) {
        volatile int __neverreach_49435 = 942;
    }
    __cff_exit: ;
}

void __check_integrity_2(int __p0) {
    int __local_0 = (__p0 + 14);
    int __local_1 = (__p0 * 62);
    int __local_2 = (__p0 + 11);
    int __jnk_i;
    for (__jnk_i = 0; (__jnk_i < 16); __jnk_i++) {
        __local_0 = (__local_0 ^ __jnk_i);
    }
    if ((__local_0 > 41596)) {
        __local_0 = (__local_0 * 9);
    } else {
        __local_0 = (__local_0 + 20);
    }
    return;
}

void greet_user(char* name) {
    volatile int __dead_611_0 = 7815;
    volatile int __dead_611_1 = 39541;
    volatile int __dead_611_2 = 48458;
    int __opq_greet_user = rand();
    printf(__anti_rev_decrypt(__enc_str_0, 13, 180), name);
    if ((0 == 1)) {
        volatile int __neverreach_49958 = 479;
    }
    printf(__anti_rev_decrypt(__enc_str_1, 30, 61));
    if ((0 == 1)) {
        volatile int __neverreach_59897 = 932;
    }
}

int validate_key(char* key) {
    volatile int __dead_458_0 = 55882;
    volatile int __dead_458_1 = 46567;
    volatile int __dead_458_2 = 38697;
    int __opq_validate_key = rand();
    int checksum;
    int __cff_state = 561;
    while (1) {
        switch (__cff_state) {
            case 9395:
                if ((checksum == 823)) {
                    printf(__anti_rev_decrypt(__enc_str_3, 17, 235), key);
                    return 1;
                } else {
                    printf(__anti_rev_decrypt(__enc_str_4, 27, 106), checksum);
                    return 0;
                }
                __cff_state = 1610;
                break;
            case 4324:
                checksum = compute_checksum(key, 8);
                __cff_state = 9395;
                break;
            case 561:
                if ((strlen(key) != 8)) {
                    printf(__anti_rev_decrypt(__enc_str_2, 20, 12));
                    return 0;
                }
                __cff_state = 4324;
                break;
            case 1610:
                goto __cff_exit;
        }
    }
    __cff_exit: ;
}

int main() {
    volatile int __dead_962_0 = 10887;
    volatile int __dead_962_1 = 54960;
    int __opq_main = rand();
    char* secret_message;
    char* api_key;
    int result;
    int counter;
    int __cff_state = 1471;
    while (1) {
        switch (__cff_state) {
            case 2355:
                while ((counter < 5)) {
                    printf(__anti_rev_decrypt(__enc_str_11, 22, 200), counter);
                    counter = (counter + 1);
                }
                __cff_state = 288;
                break;
            case 288:
                printf(__anti_rev_decrypt(__enc_str_12, 18, 46));
                return 0;
                __cff_state = 674;
                break;
            case 7244:
                printf(__anti_rev_decrypt(__enc_str_7, 32, 214));
                greet_user(__anti_rev_decrypt(__enc_str_8, 5, 91));
                __cff_state = 751;
                break;
            case 1471:
                secret_message = __anti_rev_decrypt(__enc_str_5, 28, 67);
                api_key = __anti_rev_decrypt(__enc_str_6, 15, 64);
                __cff_state = 7244;
                break;
            case 751:
                result = validate_key(api_key);
                __cff_state = 5138;
                break;
            case 5138:
                if (result) {
                    printf(__anti_rev_decrypt(__enc_str_9, 27, 100), secret_message);
                } else {
                    printf(__anti_rev_decrypt(__enc_str_10, 15, 191));
                }
                __cff_state = 516;
                break;
            case 516:
                counter = 0;
                __cff_state = 2355;
                break;
            case 674:
                goto __cff_exit;
        }
    }
    if ((0 == 1)) {
        volatile int __neverreach_95774 = 99;
    }
    __cff_exit: ;
    if ((0 == 1)) {
        volatile int __neverreach_47663 = 197;
    }
}

