/*
 * eqos-kms-probe: proves that pixels reach the screen through kernel
 * modesetting, with nothing between this program and the kernel but libdrm.
 *
 * Finds the first DRM device with a connected display, sets its preferred
 * mode on a dumb buffer painted in four known quadrants, prints one line,
 * keeps the picture up for the number of seconds given (default 10) and
 * restores what was there before.
 *
 *   EQUANTICOS_KMS_OK card=card0 connector=Virtual-1 mode=1280x800@60
 *   EQUANTICOS_KMS_FAIL <reason>
 *
 * The quadrant colours are part of the test's contract: images/desktop/image.toml checks
 * them in a screenshot of the display device.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
#include <xf86drm.h>
#include <xf86drmMode.h>

/* XRGB8888 */
static const uint32_t TOP_LEFT = 0x00e0352b;
static const uint32_t TOP_RIGHT = 0x002bb24c;
static const uint32_t BOTTOM_LEFT = 0x001e5eff;
static const uint32_t BOTTOM_RIGHT = 0x00f5f5f7;

static int fail(const char *what)
{
    printf("EQUANTICOS_KMS_FAIL %s%s%s\n", what, errno ? ": " : "", errno ? strerror(errno) : "");
    fflush(stdout);
    return 1;
}

static drmModeModeInfo *preferred_mode(drmModeConnector *conn)
{
    for (int i = 0; i < conn->count_modes; i++)
        if (conn->modes[i].type & DRM_MODE_TYPE_PREFERRED)
            return &conn->modes[i];
    return conn->count_modes > 0 ? &conn->modes[0] : NULL;
}

/* A CRTC that can drive this connector: its current one, else any free match. */
static uint32_t pick_crtc(int fd, drmModeRes *res, drmModeConnector *conn)
{
    if (conn->encoder_id) {
        drmModeEncoder *enc = drmModeGetEncoder(fd, conn->encoder_id);
        if (enc) {
            uint32_t crtc = enc->crtc_id;
            drmModeFreeEncoder(enc);
            if (crtc)
                return crtc;
        }
    }
    for (int e = 0; e < conn->count_encoders; e++) {
        drmModeEncoder *enc = drmModeGetEncoder(fd, conn->encoders[e]);
        if (!enc)
            continue;
        for (int c = 0; c < res->count_crtcs; c++) {
            if (enc->possible_crtcs & (1u << c)) {
                uint32_t crtc = res->crtcs[c];
                drmModeFreeEncoder(enc);
                return crtc;
            }
        }
        drmModeFreeEncoder(enc);
    }
    return 0;
}

int main(int argc, char **argv)
{
    unsigned hold = argc > 1 ? (unsigned)atoi(argv[1]) : 10;
    char path[32];
    int fd = -1;
    drmModeRes *res = NULL;
    drmModeConnector *conn = NULL;

    /* The first card with a connected display that has a mode. */
    for (int n = 0; n < 8 && !conn; n++) {
        snprintf(path, sizeof path, "/dev/dri/card%d", n);
        fd = open(path, O_RDWR | O_CLOEXEC);
        if (fd < 0)
            continue;
        res = drmModeGetResources(fd);
        for (int i = 0; res && i < res->count_connectors && !conn; i++) {
            drmModeConnector *c = drmModeGetConnector(fd, res->connectors[i]);
            if (c && c->connection == DRM_MODE_CONNECTED && c->count_modes > 0)
                conn = c;
            else if (c)
                drmModeFreeConnector(c);
        }
        if (!conn) {
            if (res)
                drmModeFreeResources(res);
            res = NULL;
            close(fd);
            fd = -1;
        }
    }
    errno = 0;
    if (!conn)
        return fail("no-connected-display");

    drmModeModeInfo *mode = preferred_mode(conn);
    uint32_t crtc_id = pick_crtc(fd, res, conn);
    if (!crtc_id)
        return fail("no-crtc");

    struct drm_mode_create_dumb create = {
        .width = mode->hdisplay, .height = mode->vdisplay, .bpp = 32,
    };
    if (drmIoctl(fd, DRM_IOCTL_MODE_CREATE_DUMB, &create))
        return fail("create-dumb");
    uint32_t fb_id;
    if (drmModeAddFB(fd, create.width, create.height, 24, 32, create.pitch, create.handle, &fb_id))
        return fail("add-fb");
    struct drm_mode_map_dumb map = { .handle = create.handle };
    if (drmIoctl(fd, DRM_IOCTL_MODE_MAP_DUMB, &map))
        return fail("map-dumb");
    uint8_t *pixels = mmap(NULL, create.size, PROT_READ | PROT_WRITE, MAP_SHARED, fd, map.offset);
    if (pixels == MAP_FAILED)
        return fail("mmap");

    for (uint32_t y = 0; y < create.height; y++) {
        uint32_t *row = (uint32_t *)(pixels + (size_t)y * create.pitch);
        for (uint32_t x = 0; x < create.width; x++) {
            int right = x >= create.width / 2, bottom = y >= create.height / 2;
            row[x] = bottom ? (right ? BOTTOM_RIGHT : BOTTOM_LEFT)
                            : (right ? TOP_RIGHT : TOP_LEFT);
        }
    }

    drmModeCrtc *saved = drmModeGetCrtc(fd, crtc_id);
    if (drmModeSetCrtc(fd, crtc_id, fb_id, 0, 0, &conn->connector_id, 1, mode))
        return fail("set-crtc");

    printf("EQUANTICOS_KMS_OK card=%s connector=%s-%u mode=%ux%u@%u\n",
           strrchr(path, '/') + 1,
           drmModeGetConnectorTypeName(conn->connector_type) ?: "unknown",
           conn->connector_type_id, mode->hdisplay, mode->vdisplay, mode->vrefresh);
    fflush(stdout);
    sleep(hold);

    if (saved) {
        drmModeSetCrtc(fd, saved->crtc_id, saved->buffer_id, saved->x, saved->y,
                       &conn->connector_id, 1, &saved->mode);
        drmModeFreeCrtc(saved);
    }
    munmap(pixels, create.size);
    drmModeRmFB(fd, fb_id);
    struct drm_mode_destroy_dumb destroy = { .handle = create.handle };
    drmIoctl(fd, DRM_IOCTL_MODE_DESTROY_DUMB, &destroy);
    drmModeFreeConnector(conn);
    drmModeFreeResources(res);
    close(fd);
    return 0;
}
