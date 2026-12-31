#import <Foundation/Foundation.h>
#import <Security/Security.h>
#import <mach/message.h>
#import <sys/socket.h>
#import <sys/un.h>

// Copies the team of the signature of this process. 0 for a signature with no team, -1 when it cannot be read.
int32_t anima_own_team(char *out, size_t size) {
    SecCodeRef code = NULL;
    SecStaticCodeRef file = NULL;
    CFDictionaryRef shown = NULL;
    int32_t length = -1;
    if (SecCodeCopySelf(kSecCSDefaultFlags, &code) == errSecSuccess &&
        SecCodeCopyStaticCode(code, kSecCSDefaultFlags, &file) == errSecSuccess &&
        SecCodeCopySigningInformation(file, kSecCSSigningInformation, &shown) == errSecSuccess) {
        NSString *team = ((__bridge NSDictionary *)shown)[(__bridge NSString *)kSecCodeInfoTeamIdentifier];
        length = 0;
        if (team != nil) {
            length = [team getCString:out maxLength:size encoding:NSASCIIStringEncoding] ? (int32_t)strlen(out) : -1;
        }
    }
    if (shown != NULL) CFRelease(shown);
    if (file != NULL) CFRelease(file);
    if (code != NULL) CFRelease(code);
    return length;
}

// Whether the process at the other end of this socket meets a code requirement. The audit token names that process, so a
// process that takes the same number later cannot pass.
bool anima_peer_meets(int socket, const char *text) {
    audit_token_t token;
    socklen_t size = sizeof(token);
    if (getsockopt(socket, SOL_LOCAL, LOCAL_PEERTOKEN, &token, &size) != 0 || size != sizeof(token)) {
        return false;
    }
    NSDictionary *who = @{(__bridge NSString *)kSecGuestAttributeAudit : [NSData dataWithBytes:&token length:sizeof(token)]};
    SecCodeRef peer = NULL;
    SecRequirementRef requirement = NULL;
    bool meets = SecRequirementCreateWithString((__bridge CFStringRef)@(text), kSecCSDefaultFlags, &requirement) == errSecSuccess &&
                 SecCodeCopyGuestWithAttributes(NULL, (__bridge CFDictionaryRef)who, kSecCSDefaultFlags, &peer) == errSecSuccess &&
                 SecCodeCheckValidity(peer, kSecCSDefaultFlags, requirement) == errSecSuccess;
    if (requirement != NULL) CFRelease(requirement);
    if (peer != NULL) CFRelease(peer);
    return meets;
}
