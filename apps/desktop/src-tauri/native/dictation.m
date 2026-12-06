#import <AVFoundation/AVFoundation.h>
#import <Foundation/Foundation.h>
#import <Speech/Speech.h>
#include <math.h>
#include <stdatomic.h>
#include <stdlib.h>
#include <string.h>

@interface AnimaDictation : NSObject {
    @public atomic_int peak;
}
@property(nonatomic, copy) NSString *token;
@property(nonatomic, copy) NSString *phase;
@property(nonatomic, copy) NSString *reason;
@property(nonatomic, copy) NSString *text;
@property(nonatomic, strong) SFSpeechRecognizer *recognizer;
@property(nonatomic, strong) SFSpeechAudioBufferRecognitionRequest *request;
@property(nonatomic, strong) SFSpeechRecognitionTask *task;
@property(nonatomic, strong) AVAudioEngine *engine;
@property(nonatomic) BOOL tapped;
@property(nonatomic) BOOL confirmed;
@end

@implementation AnimaDictation
- (instancetype)init {
    if (self = [super init]) atomic_init(&peak, 0);
    return self;
}
@end

// UI state and AVAudioEngine mutations belong to the main queue.
static AnimaDictation *active;
static NSMutableOrderedSet<NSString *> *cancelled;
static const NSUInteger MaxCancelled = 64;

static void stopAudio(AnimaDictation *session) {
    if (session.tapped) {
        [session.engine.inputNode removeTapOnBus:0];
        session.tapped = NO;
    }
    [session.engine stop];
    session.engine = nil;
    [session.request endAudio];
}

static void cancel(AnimaDictation *session) {
    if (session == nil) return;
    if (active == session) active = nil;
    stopAudio(session);
    [session.task cancel];
    session.task = nil;
    session.request = nil;
}

static void fail(AnimaDictation *session, NSString *reason) {
    stopAudio(session);
    session.reason = reason;
    session.phase = @"failed";
    [session.task cancel];
    session.task = nil;
    session.request = nil;
}

static SFSpeechRecognizer *localRecognizer(void) {
    NSBundle *bundle = NSBundle.mainBundle;
    if (![bundle objectForInfoDictionaryKey:@"NSMicrophoneUsageDescription"] ||
        ![bundle objectForInfoDictionaryKey:@"NSSpeechRecognitionUsageDescription"]) {
        return nil;
    }
    SFSpeechRecognizer *recognizer = [[SFSpeechRecognizer alloc] initWithLocale:NSLocale.currentLocale];
    return recognizer.supportsOnDeviceRecognition ? recognizer : nil;
}

static void recognize(AnimaDictation *session) {
    if (active != session) return;
    AVAudioEngine *engine = [[AVAudioEngine alloc] init];
    AVAudioInputNode *input = engine.inputNode;
    AVAudioFormat *format = [input outputFormatForBus:0];
    if (format.channelCount == 0 || format.sampleRate <= 0) {
        fail(session, @"No microphone is available.");
        return;
    }

    SFSpeechAudioBufferRecognitionRequest *request = [[SFSpeechAudioBufferRecognitionRequest alloc] init];
    request.requiresOnDeviceRecognition = YES;
    request.shouldReportPartialResults = NO;
    if (session.recognizer == nil || !session.recognizer.supportsOnDeviceRecognition ||
        !session.recognizer.isAvailable) {
        fail(session, @"On-device speech recognition is unavailable for the system language.");
        return;
    }

    session.engine = engine;
    session.request = request;
    __weak AnimaDictation *weakSession = session;
    session.task = [session.recognizer recognitionTaskWithRequest:request
        resultHandler:^(SFSpeechRecognitionResult *result, NSError *error) {
            dispatch_async(dispatch_get_main_queue(), ^{
                AnimaDictation *current = weakSession;
                if (current == nil || current != active || [current.phase isEqualToString:@"failed"]) return;
                if (result.isFinal) {
                    current.text = result.bestTranscription.formattedString;
                    current.phase = @"ready";
                    stopAudio(current);
                    current.task = nil;
                    current.request = nil;
                } else if (error != nil) {
                    fail(current, @"The system could not transcribe this recording.");
                }
            });
        }];
    AVAudioNodeTapBlock tap = ^(AVAudioPCMBuffer *buffer, AVAudioTime *time) {
        (void)time;
        [request appendAudioPCMBuffer:buffer];
        AnimaDictation *current = weakSession;
        if (current == nil || buffer.floatChannelData == NULL) return;
        const float *channel = buffer.floatChannelData[0];
        float level = 0;
        for (AVAudioFrameCount i = 0; i < buffer.frameLength; i += 8) {
            level = fmaxf(level, fabsf(channel[i]));
        }
        atomic_store_explicit(&current->peak, (int)(fminf(1, 2 * level) * 100), memory_order_relaxed);
    };
    const AVAudioFrameCount frames = (AVAudioFrameCount)ceil(format.sampleRate * 0.12);
    @try {
#if __MAC_OS_X_VERSION_MAX_ALLOWED >= 270000
        if (@available(macOS 27.0, *)) {
            session.tapped = [input installTapOnBus:0 bufferSize:frames format:format error:nil block:tap];
        } else
#endif
        {
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
            [input installTapOnBus:0 bufferSize:frames format:format block:tap];
#pragma clang diagnostic pop
            session.tapped = YES;
        }
    } @catch (NSException *exception) {
        (void)exception;
        session.tapped = NO;
    }
    if (!session.tapped) {
        fail(session, @"The microphone format changed before recording started.");
        return;
    }
    [engine prepare];
    NSError *error = nil;
    if (![engine startAndReturnError:&error]) {
        fail(session, @"The microphone could not start.");
        return;
    }
    session.phase = @"recording";
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 55 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
        AnimaDictation *current = weakSession;
        if (current == nil || current != active) return;
        if ([current.phase isEqualToString:@"recording"]) {
            current.phase = @"transcribing";
            stopAudio(current);
        }
    });
}

static void prepare(AnimaDictation *session) {
    __weak AnimaDictation *weakSession = session;
    [SFSpeechRecognizer requestAuthorization:^(SFSpeechRecognizerAuthorizationStatus status) {
        dispatch_async(dispatch_get_main_queue(), ^{
            AnimaDictation *current = weakSession;
            if (current == nil || current != active) return;
            if (status != SFSpeechRecognizerAuthorizationStatusAuthorized) {
                fail(current, @"Allow Speech Recognition for Anima in Privacy & Security.");
                return;
            }
            [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio completionHandler:^(BOOL allowed) {
                dispatch_async(dispatch_get_main_queue(), ^{
                    if (current != active) return;
                    if (!allowed) {
                        fail(current, @"Allow the microphone for Anima in Privacy & Security.");
                        return;
                    }
                    recognize(current);
                });
            }];
        });
    }];
}

static NSDictionary *status(AnimaDictation *session) {
    if (session == nil) return @{@"state": @"idle"};
    if ([session.phase isEqualToString:@"failed"]) {
        NSDictionary *reply = @{@"state": session.phase, @"reason": session.reason};
        cancel(session);
        return reply;
    }
    if (session.confirmed && [session.phase isEqualToString:@"ready"]) {
        NSDictionary *reply = @{@"state": @"done", @"text": session.text ?: @""};
        cancel(session);
        return reply;
    }
    if ([session.phase isEqualToString:@"recording"]) {
        return @{@"state": session.phase, @"level": @(atomic_load_explicit(&session->peak, memory_order_relaxed) / 100.0)};
    }
    return @{@"state": session.phase};
}

static NSDictionary *run(NSString *verb, NSString *token) {
    if ([verb isEqualToString:@"probe"]) {
        return @{@"state": localRecognizer() == nil ? @"unavailable" : @"idle"};
    }
    if ([verb isEqualToString:@"cancel_all"]) {
        cancel(active);
        return @{@"state": @"idle"};
    }
    if ([verb isEqualToString:@"start"]) {
        if ([cancelled containsObject:token]) return @{@"state": @"idle"};
        if (active != nil) return @{@"state": @"busy"};
        SFSpeechRecognizer *recognizer = localRecognizer();
        if (recognizer == nil) return @{@"state": @"unavailable"};
        AnimaDictation *session = [[AnimaDictation alloc] init];
        session.token = token;
        session.phase = @"preparing";
        session.recognizer = recognizer;
        active = session;
        prepare(session);
        __weak AnimaDictation *weakSession = session;
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 90 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
            AnimaDictation *current = weakSession;
            if (current != nil && current == active) cancel(current);
        });
        return status(session);
    }
    AnimaDictation *session = [active.token isEqualToString:token] ? active : nil;
    if ([verb isEqualToString:@"cancel"]) {
        // An IPC cancel can reach the main queue before a previously submitted start.
        if (cancelled == nil) cancelled = [NSMutableOrderedSet orderedSet];
        [cancelled addObject:token];
        if (cancelled.count > MaxCancelled) [cancelled removeObjectAtIndex:0];
        cancel(session);
        return @{@"state": @"idle"};
    }
    if (session != nil && [verb isEqualToString:@"finish"] &&
        ![session.phase isEqualToString:@"preparing"]) {
        session.confirmed = YES;
        if ([session.phase isEqualToString:@"recording"]) {
            session.phase = @"transcribing";
            stopAudio(session);
        }
    }
    return status(session);
}

char *anima_dictation_action(const char *verb, const char *token) {
    @autoreleasepool {
        NSDictionary *reply = run(@(verb), @(token));
        NSData *bytes = [NSJSONSerialization dataWithJSONObject:reply options:0 error:nil];
        NSString *json = [[NSString alloc] initWithData:bytes encoding:NSUTF8StringEncoding];
        const char *utf8 = json.UTF8String;
        return utf8 == NULL ? NULL : strdup(utf8);
    }
}

void anima_dictation_free(char *reply) {
    free(reply);
}
