// The few calls of libvpx that Anima needs, with no struct of libvpx in them, so Rust need not know their layout.

#include <stdlib.h>

#include "vpx/vp8cx.h"
#include "vpx/vpx_encoder.h"

typedef struct {
  vpx_codec_ctx_t codec;
  vpx_codec_enc_cfg_t config;
  vpx_codec_pts_t frame;
} encoder;

typedef struct {
  const unsigned char *brightness, *blue_side, *red_side;
  // One byte for each block of 16 by 16 pixels: 0 when the block is as it was in the frame before.
  const unsigned char *changed;
} picture;

typedef struct {
  const unsigned char *bytes;
  size_t length;
  int key;
} frame;

encoder *anima_vp8_encoder_new(unsigned width, unsigned height, unsigned frames_per_second, unsigned kilobits);
int anima_vp8_encoder_set_rate(encoder *encoder, unsigned kilobits);
int anima_vp8_encoder_encode(encoder *encoder, const picture *picture, frame *made);
void anima_vp8_encoder_free(encoder *encoder);

static void configure(vpx_codec_enc_cfg_t *config) {
  // Each frame comes out of the call that it went into, and none is left out: a client that is told of a change must
  // get it.
  config->g_threads = 1;
  config->g_lag_in_frames = 0;
  config->rc_dropframe_thresh = 0;
  // The tunnel loses nothing, so only the first frame needs none before it. A key frame is large.
  config->g_error_resilient = 0;
  config->kf_mode = VPX_KF_DISABLED;
  // A tenth of a second of the rate is the most that a frame may be ahead of it: more would wait on a slow line.
  config->rc_end_usage = VPX_CBR;
  config->rc_buf_initial_sz = 100;
  config->rc_buf_optimal_sz = 100;
  config->rc_buf_sz = 200;
  config->rc_undershoot_pct = 100;
  config->rc_overshoot_pct = 15;
  // 0 is the finest and 63 the coarsest. Finer than 16 made some pictures eight times larger for no gain that the eye
  // sees, and the exact picture follows when the screen is still.
  config->rc_min_quantizer = 16;
  config->rc_max_quantizer = 63;
}

static int control(vpx_codec_ctx_t *codec) {
  // Faster than 6 leaves out the search for moved parts: a page that scrolls then takes two to three times the bits.
  return vpx_codec_control(codec, VP8E_SET_CPUUSED, -6) || vpx_codec_control(codec, VP8E_SET_SCREEN_CONTENT_MODE, 1) ||
         vpx_codec_control(codec, VP8E_SET_STATIC_THRESHOLD, 100) ||
         vpx_codec_control(codec, VP8E_SET_NOISE_SENSITIVITY, 0) ||
         vpx_codec_control(codec, VP8E_SET_TOKEN_PARTITIONS, VP8_ONE_TOKENPARTITION);
}

encoder *anima_vp8_encoder_new(unsigned width, unsigned height, unsigned frames_per_second, unsigned kilobits) {
  encoder *made = calloc(1, sizeof *made);
  if (made == NULL) return NULL;
  if (vpx_codec_enc_config_default(vpx_codec_vp8_cx(), &made->config, 0)) {
    free(made);
    return NULL;
  }
  configure(&made->config);
  made->config.g_w = width;
  made->config.g_h = height;
  made->config.g_timebase.num = 1;
  made->config.g_timebase.den = (int)frames_per_second;
  made->config.rc_target_bitrate = kilobits;
  if (vpx_codec_enc_init(&made->codec, vpx_codec_vp8_cx(), &made->config, 0)) {
    free(made);
    return NULL;
  }
  if (control(&made->codec)) {
    anima_vp8_encoder_free(made);
    return NULL;
  }
  return made;
}

int anima_vp8_encoder_set_rate(encoder *encoder, unsigned kilobits) {
  encoder->config.rc_target_bitrate = kilobits;
  return vpx_codec_enc_config_set(&encoder->codec, &encoder->config);
}

int anima_vp8_encoder_encode(encoder *encoder, const picture *picture, frame *made) {
  const unsigned width = encoder->config.g_w, height = encoder->config.g_h;
  // libvpx reads the picture and the map, but its types have no `const`.
  vpx_active_map_t map = {(unsigned char *)picture->changed, (height + 15) / 16, (width + 15) / 16};
  vpx_image_t image;
  if (vpx_codec_control(&encoder->codec, VP8E_SET_ACTIVEMAP, &map)) return 1;
  if (!vpx_img_wrap(&image, VPX_IMG_FMT_I420, width, height, 1, (unsigned char *)picture->brightness)) return 1;
  image.planes[VPX_PLANE_U] = (unsigned char *)picture->blue_side;
  image.planes[VPX_PLANE_V] = (unsigned char *)picture->red_side;
  image.stride[VPX_PLANE_Y] = (int)width;
  image.stride[VPX_PLANE_U] = image.stride[VPX_PLANE_V] = (int)(width / 2);
  if (vpx_codec_encode(&encoder->codec, &image, encoder->frame++, 1, 0, VPX_DL_REALTIME)) return 1;
  vpx_codec_iter_t at = NULL;
  const vpx_codec_cx_pkt_t *packet;
  while ((packet = vpx_codec_get_cx_data(&encoder->codec, &at)) != NULL) {
    if (packet->kind != VPX_CODEC_CX_FRAME_PKT) continue;
    made->bytes = packet->data.frame.buf;
    made->length = packet->data.frame.sz;
    made->key = (packet->data.frame.flags & VPX_FRAME_IS_KEY) != 0;
    return 0;
  }
  return 1;
}

void anima_vp8_encoder_free(encoder *encoder) {
  vpx_codec_destroy(&encoder->codec);
  free(encoder);
}

#ifdef WITH_DECODER

#include "vpx/vp8dx.h"
#include "vpx/vpx_decoder.h"

typedef struct {
  const unsigned char *planes[3];
  size_t strides[3];
  size_t width, height;
} shown;

vpx_codec_ctx_t *anima_vp8_decoder_new(void);
int anima_vp8_decoder_decode(vpx_codec_ctx_t *decoder, const unsigned char *bytes, unsigned length, shown *shown);
void anima_vp8_decoder_free(vpx_codec_ctx_t *decoder);

vpx_codec_ctx_t *anima_vp8_decoder_new(void) {
  vpx_codec_ctx_t *made = calloc(1, sizeof *made);
  if (made != NULL && vpx_codec_dec_init(made, vpx_codec_vp8_dx(), NULL, 0)) {
    free(made);
    return NULL;
  }
  return made;
}

int anima_vp8_decoder_decode(vpx_codec_ctx_t *decoder, const unsigned char *bytes, unsigned length, shown *shown) {
  if (vpx_codec_decode(decoder, bytes, length, NULL, 0)) return 1;
  vpx_codec_iter_t at = NULL;
  const vpx_image_t *image = vpx_codec_get_frame(decoder, &at);
  if (image == NULL) return 1;
  for (int plane = 0; plane < 3; plane++) {
    if (image->stride[plane] < 0) return 1;
    shown->planes[plane] = image->planes[plane];
    shown->strides[plane] = (size_t)image->stride[plane];
  }
  shown->width = image->d_w;
  shown->height = image->d_h;
  return 0;
}

void anima_vp8_decoder_free(vpx_codec_ctx_t *decoder) {
  vpx_codec_destroy(decoder);
  free(decoder);
}

#endif
