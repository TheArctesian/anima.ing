#include <CoreGraphics/CoreGraphics.h>
#include <CoreMedia/CoreMedia.h>
#include <CoreVideo/CoreVideo.h>
#include <ImageIO/ImageIO.h>
#include <VideoToolbox/VideoToolbox.h>
#include <stdbool.h>
#include <stdlib.h>

enum { max_configuration = 16 * 1024, max_picture = 4 * 1024 * 1024 - 5 };

typedef struct {
    const uint8_t *configuration;
    size_t configuration_len;
    const uint8_t *picture;
    size_t picture_len;
    bool key;
} Output;

typedef struct {
    VTCompressionSessionRef session;
    uint16_t source_width;
    uint16_t source_height;
    uint16_t width;
    uint16_t height;
    int64_t frame;
    uint8_t configuration[max_configuration];
    uint8_t picture[max_picture];
    Output output;
} Encoder;

static size_t configuration_for(CMSampleBufferRef sample, uint8_t *destination) {
    CMFormatDescriptionRef format = CMSampleBufferGetFormatDescription(sample);
    if (!format) return 0;
    int length_width = 0;
    if (CMVideoFormatDescriptionGetH264ParameterSetAtIndex(
            format, 0, NULL, NULL, NULL, &length_width) != noErr || length_width != 4) {
        return 0;
    }
    CFDictionaryRef atoms = CMFormatDescriptionGetExtension(
        format, kCMFormatDescriptionExtension_SampleDescriptionExtensionAtoms);
    if (!atoms || CFGetTypeID(atoms) != CFDictionaryGetTypeID()) return 0;
    CFDataRef avcc = CFDictionaryGetValue(atoms, CFSTR("avcC"));
    if (!avcc || CFGetTypeID(avcc) != CFDataGetTypeID()) return 0;
    CFIndex size = CFDataGetLength(avcc);
    if (size < 7 || size > max_configuration) return 0;
    CFDataGetBytes(avcc, CFRangeMake(0, size), destination);
    return (size_t)size;
}

static bool is_key(CMSampleBufferRef sample) {
    CFArrayRef attachments = CMSampleBufferGetSampleAttachmentsArray(sample, false);
    if (!attachments || CFArrayGetCount(attachments) != 1) return false;
    CFDictionaryRef entry = CFArrayGetValueAtIndex(attachments, 0);
    return CFDictionaryGetValue(entry, kCMSampleAttachmentKey_NotSync) != kCFBooleanTrue;
}

static void receive(void *context, void *source, OSStatus status, VTEncodeInfoFlags flags,
                    CMSampleBufferRef sample) {
    (void)source;
    Encoder *encoder = context;
    if (status != noErr || (flags & kVTEncodeInfo_FrameDropped) || !sample ||
        !CMSampleBufferDataIsReady(sample)) return;
    CMBlockBufferRef block = CMSampleBufferGetDataBuffer(sample);
    if (!block) return;
    size_t size = CMBlockBufferGetDataLength(block);
    if (size == 0 || size > max_picture ||
        CMBlockBufferCopyDataBytes(block, 0, size, encoder->picture) != noErr) return;
    bool key = is_key(sample);
    size_t config = key ? configuration_for(sample, encoder->configuration) : 0;
    encoder->output = (Output){ encoder->configuration, config, encoder->picture, size, key };
}

void anima_avc_close(Encoder *encoder) {
    if (encoder->session) {
        VTCompressionSessionInvalidate(encoder->session);
        CFRelease(encoder->session);
    }
    free(encoder);
}

Encoder *anima_avc_open(uint16_t width, uint16_t height) {
    Encoder *encoder = calloc(1, sizeof(*encoder));
    if (!encoder) return NULL;
    encoder->source_width = width;
    encoder->source_height = height;
    encoder->width = width + width % 2;
    encoder->height = height + height % 2;
    OSStatus status = VTCompressionSessionCreate(
        NULL, encoder->width, encoder->height, kCMVideoCodecType_H264, NULL, NULL, NULL,
        receive, encoder, &encoder->session);
    if (status == noErr &&
        VTSessionSetProperty(encoder->session, kVTCompressionPropertyKey_RealTime,
                             kCFBooleanTrue) == noErr &&
        VTSessionSetProperty(encoder->session, kVTCompressionPropertyKey_AllowFrameReordering,
                             kCFBooleanFalse) == noErr &&
        VTSessionSetProperty(encoder->session, kVTCompressionPropertyKey_ProfileLevel,
                             kVTProfileLevel_H264_Baseline_AutoLevel) == noErr &&
        VTCompressionSessionPrepareToEncodeFrames(encoder->session) == noErr) return encoder;
    anima_avc_close(encoder);
    return NULL;
}

static bool supported_pixels(CGImageSourceRef source) {
    CFDictionaryRef metadata = CGImageSourceCopyPropertiesAtIndex(source, 0, NULL);
    if (!metadata) return false;
    CFNumberRef width = CFDictionaryGetValue(metadata, kCGImagePropertyPixelWidth);
    CFNumberRef height = CFDictionaryGetValue(metadata, kCGImagePropertyPixelHeight);
    int x = 0;
    int y = 0;
    bool supported = width && height && CFGetTypeID(width) == CFNumberGetTypeID() &&
        CFGetTypeID(height) == CFNumberGetTypeID() &&
        CFNumberGetValue(width, kCFNumberIntType, &x) &&
        CFNumberGetValue(height, kCFNumberIntType, &y) &&
        x > 0 && y > 0 && x <= 1280 && y <= 1280;
    CFRelease(metadata);
    return supported;
}

static CGImageRef read_png(const uint8_t *png, size_t size) {
    CFDataRef bytes = CFDataCreateWithBytesNoCopy(NULL, png, (CFIndex)size, kCFAllocatorNull);
    if (!bytes) return NULL;
    CGImageSourceRef source = CGImageSourceCreateWithData(bytes, NULL);
    CGImageRef image = NULL;
    if (source) {
        if (CGImageSourceGetCount(source) == 1 && supported_pixels(source)) {
            image = CGImageSourceCreateImageAtIndex(source, 0, NULL);
        }
        CFRelease(source);
    }
    CFRelease(bytes);
    return image;
}

static bool draw(CVPixelBufferRef pixels, CGImageRef image, const Encoder *encoder) {
    if (CVPixelBufferLockBaseAddress(pixels, 0) != kCVReturnSuccess) return false;
    CGColorSpaceRef rgb = CGColorSpaceCreateDeviceRGB();
    CGContextRef ctx = rgb ? CGBitmapContextCreate(
        CVPixelBufferGetBaseAddress(pixels), encoder->width, encoder->height, 8,
        CVPixelBufferGetBytesPerRow(pixels), rgb,
        (CGBitmapInfo)kCGImageAlphaPremultipliedFirst | kCGBitmapByteOrder32Little) : NULL;
    if (rgb) CGColorSpaceRelease(rgb);
    if (ctx) {
        CGContextSetBlendMode(ctx, kCGBlendModeCopy);
        CGContextDrawImage(ctx, CGRectMake(0, 0, encoder->width, encoder->height), image);
        CGContextRelease(ctx);
    }
    CVPixelBufferUnlockBaseAddress(pixels, 0);
    return ctx != NULL;
}

static CVPixelBufferRef frame_pixels(const Encoder *encoder, const uint8_t *png, size_t size) {
    CGImageRef image = read_png(png, size);
    if (!image) return NULL;
    CVPixelBufferRef pixels = NULL;
    size_t width = CGImageGetWidth(image);
    size_t height = CGImageGetHeight(image);
    if (width == encoder->source_width && height == encoder->source_height &&
        CVPixelBufferCreate(NULL, encoder->width, encoder->height, kCVPixelFormatType_32BGRA,
                            NULL, &pixels) == kCVReturnSuccess &&
        !draw(pixels, image, encoder)) {
        CFRelease(pixels);
        pixels = NULL;
    }
    CGImageRelease(image);
    return pixels;
}

static CFDictionaryRef key_options(void) {
    const void *key = kVTEncodeFrameOptionKey_ForceKeyFrame;
    const void *value = kCFBooleanTrue;
    return CFDictionaryCreate(NULL, &key, &value, 1, &kCFTypeDictionaryKeyCallBacks,
                              &kCFTypeDictionaryValueCallBacks);
}

Output anima_avc_encode(Encoder *encoder, const uint8_t *png, size_t size, bool force_key) {
    if (!encoder->session) return (Output){0};
    CVPixelBufferRef pixels = frame_pixels(encoder, png, size);
    if (!pixels) return (Output){0};
    CFDictionaryRef options = force_key ? key_options() : NULL;
    if (force_key && !options) {
        CFRelease(pixels);
        return (Output){0};
    }
    encoder->output = (Output){0};
    OSStatus status = VTCompressionSessionEncodeFrame(
        encoder->session, pixels, CMTimeMake(encoder->frame++, 30), kCMTimeInvalid, options,
        NULL, NULL);
    if (options) CFRelease(options);
    CFRelease(pixels);
    // A successful completion emits all callbacks before the owned buffers are read.
    OSStatus completed = VTCompressionSessionCompleteFrames(encoder->session, kCMTimeInvalid);
    if (status != noErr || completed != noErr || !encoder->output.picture ||
        (force_key && !encoder->output.key) ||
        (encoder->output.key && encoder->output.configuration_len == 0)) {
        VTCompressionSessionInvalidate(encoder->session);
        CFRelease(encoder->session);
        encoder->session = NULL;
        return (Output){0};
    }
    return encoder->output;
}
