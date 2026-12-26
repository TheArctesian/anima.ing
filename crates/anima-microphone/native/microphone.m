#import <AVFoundation/AVFoundation.h>
#import <AudioToolbox/AudioToolbox.h>

typedef void (*anima_samples)(void *context, const uint8_t *bytes, uint32_t count);

// One buffer is a fiftieth of a second, 320 samples of 16 bits: a stop can lose at most the buffer that is not full.
enum { BUFFERS = 8, BUFFER_BYTES = 640 };

typedef struct {
    AudioQueueRef queue;
    anima_samples each;
    void *context;
} Recording;

int32_t anima_microphone_permission(void) {
    return (int32_t)[AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
}

int32_t anima_microphone_ask(void) {
    dispatch_semaphore_t answered = dispatch_semaphore_create(0);
    [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio
                             completionHandler:^(BOOL granted) {
                               (void)granted;
                               dispatch_semaphore_signal(answered);
                             }];
    dispatch_semaphore_wait(answered, DISPATCH_TIME_FOREVER);
    return anima_microphone_permission();
}

static void filled(void *context, AudioQueueRef queue, AudioQueueBufferRef buffer, const AudioTimeStamp *start,
                   UInt32 packets, const AudioStreamPacketDescription *descriptions) {
    (void)start, (void)packets, (void)descriptions;
    Recording *recording = context;
    if (buffer->mAudioDataByteSize > 0) {
        recording->each(recording->context, buffer->mAudioData, buffer->mAudioDataByteSize);
    }
    // After a stop the queue refuses the buffer, which is then freed with the queue.
    (void)AudioQueueEnqueueBuffer(queue, buffer, 0, NULL);
}

void *anima_microphone_start(anima_samples each, void *context) {
    AudioStreamBasicDescription format = {
        .mSampleRate = 16000,
        .mFormatID = kAudioFormatLinearPCM,
        .mFormatFlags = kLinearPCMFormatFlagIsSignedInteger | kLinearPCMFormatFlagIsPacked,
        .mBytesPerPacket = 2,
        .mFramesPerPacket = 1,
        .mBytesPerFrame = 2,
        .mChannelsPerFrame = 1,
        .mBitsPerChannel = 16,
    };
    Recording *recording = calloc(1, sizeof(Recording));
    if (recording == NULL) {
        return NULL;
    }
    recording->each = each;
    recording->context = context;
    if (AudioQueueNewInput(&format, filled, recording, NULL, NULL, 0, &recording->queue) != noErr) {
        free(recording);
        return NULL;
    }
    OSStatus status = noErr;
    for (int index = 0; index < BUFFERS && status == noErr; index++) {
        AudioQueueBufferRef buffer = NULL;
        status = AudioQueueAllocateBuffer(recording->queue, BUFFER_BYTES, &buffer);
        if (status == noErr) {
            status = AudioQueueEnqueueBuffer(recording->queue, buffer, 0, NULL);
        }
    }
    if (status == noErr) {
        status = AudioQueueStart(recording->queue, NULL);
    }
    if (status != noErr) {
        AudioQueueDispose(recording->queue, true);
        free(recording);
        return NULL;
    }
    return recording;
}

// Closes the microphone. No call of `each` follows.
void anima_microphone_stop(void *handle) {
    Recording *recording = handle;
    AudioQueueStop(recording->queue, true);
    AudioQueueDispose(recording->queue, true);
    free(recording);
}
