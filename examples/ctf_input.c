#include <stdio.h>
#include <string.h>
#include <stdlib.h>

// CTF Challenge Input Program
// This program checks a password and reveals a flag.

int check_password(const char* input) {
    char correct[] = "sup3r_s3cr3t";
    int i;
    int len = strlen(correct);
    
    if (strlen(input) != len) {
        return 0;
    }
    
    for (i = 0; i < len; i++) {
        if (input[i] != correct[i]) {
            return 0;
        }
    }
    return 1;
}

void print_flag(void) {
    printf("Congratulations! You found the flag!\n");
    printf("FLAG{you_cracked_the_code}\n");
}

void print_banner(void) {
    printf("========================================\n");
    printf("    SECURE LOGIN SYSTEM v2.0\n");
    printf("========================================\n");
}

int main(int argc, char* argv[]) {
    print_banner();
    
    if (argc != 2) {
        printf("Usage: %s <password>\n", argv[0]);
        return 1;
    }
    
    printf("Checking password...\n");
    
    if (check_password(argv[1])) {
        print_flag();
    } else {
        printf("Wrong password! Try again.\n");
    }
    
    return 0;
}
