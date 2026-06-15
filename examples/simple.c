#include <stdio.h>
#include <string.h>

// A simple program that demonstrates strings, control flow, and functions.
// This is a good input for the anti-reversing compiler.

int compute_checksum(const char* data, int len) {
    int sum = 0;
    int i;
    for (i = 0; i < len; i++) {
        sum += data[i];
        if (sum > 1000) {
            sum = sum % 256;
        }
    }
    return sum;
}

void greet_user(const char* name) {
    printf("Welcome, %s!\n", name);
    printf("Your access has been granted.\n");
}

int validate_key(const char* key) {
    if (strlen(key) != 8) {
        printf("Invalid key length.\n");
        return 0;
    }
    
    int checksum = compute_checksum(key, 8);
    if (checksum == 823) {
        printf("Key accepted: %s\n", key);
        return 1;
    } else {
        printf("Key rejected. Checksum: %d\n", checksum);
        return 0;
    }
}

int main() {
    char* secret_message = "The password is: s3cur3_c0d3";
    char* api_key = "sk-abcdef123456";
    
    printf("=== Secure Application v1.0 ===\n");
    greet_user("Admin");
    
    int result = validate_key(api_key);
    
    if (result) {
        printf("Access granted! Secret: %s\n", secret_message);
    } else {
        printf("Access denied.\n");
    }
    
    int counter = 0;
    while (counter < 5) {
        printf("Processing step %d...\n", counter);
        counter = counter + 1;
    }
    
    printf("Program complete.\n");
    return 0;
}
