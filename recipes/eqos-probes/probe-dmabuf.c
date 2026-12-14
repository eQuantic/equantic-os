/*
 * eqos-probe-dmabuf: proves that the compositor shows a window whose buffer
 * comes through linux-dmabuf, the way GPU clients hand over their frames.
 *
 * Allocates a 480x300 dumb buffer on the display device, fills it with
 * eQuantic lime, exports it as a dma-buf and hands it to the compositor with
 * zwp_linux_dmabuf_v1, linear XRGB8888. Prints
 *
 *   EQUANTICOS_DMABUF_SHOWN size=480x300
 *
 * and stays until it is killed or the compositor asks it to close, when it
 * prints EQUANTICOS_DMABUF_CLOSED and exits 0; prints EQUANTICOS_DMABUF_FAIL
 * and exits 1 if anything is refused. It asks the compositor for its frame
 * through xdg-decoration. The colour is part of the boot test's contract
 * (images/desktop/image.toml).
 */
#include <drm_fourcc.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
#include <wayland-client.h>
#include <xf86drm.h>
#include "linux-dmabuf-v1-client-protocol.h"
#include "xdg-decoration-unstable-v1-client-protocol.h"
#include "xdg-shell-client-protocol.h"

#define WIDTH 480
#define HEIGHT 300
/* #acf27f, XRGB8888 */
#define COLOUR 0x00acf27fu

static struct wl_compositor *compositor;
static struct xdg_wm_base *wm_base;
static struct zwp_linux_dmabuf_v1 *dmabuf;
static struct zxdg_decoration_manager_v1 *decorations;
static int configured, closed;

static void fail(const char *why)
{
    printf("EQUANTICOS_DMABUF_FAIL %s\n", why);
    fflush(stdout);
    exit(1);
}

static void wm_ping(void *data, struct xdg_wm_base *base, uint32_t serial)
{
    (void)data;
    xdg_wm_base_pong(base, serial);
}
static const struct xdg_wm_base_listener wm_listener = { .ping = wm_ping };

static void xdg_configure(void *data, struct xdg_surface *xdg, uint32_t serial)
{
    (void)data;
    xdg_surface_ack_configure(xdg, serial);
    configured = 1;
}
static const struct xdg_surface_listener xdg_listener = { .configure = xdg_configure };

static void top_configure(void *data, struct xdg_toplevel *t, int32_t w, int32_t h, struct wl_array *s)
{
    (void)data; (void)t; (void)w; (void)h; (void)s;
}
static void top_close(void *data, struct xdg_toplevel *t)
{
    (void)data; (void)t;
    closed = 1;
}
static const struct xdg_toplevel_listener top_listener = { .configure = top_configure, .close = top_close };

static void reg_global(void *data, struct wl_registry *reg, uint32_t name, const char *iface, uint32_t version)
{
    (void)data;
    if (!strcmp(iface, wl_compositor_interface.name))
        compositor = wl_registry_bind(reg, name, &wl_compositor_interface, version < 4 ? version : 4);
    else if (!strcmp(iface, xdg_wm_base_interface.name))
        wm_base = wl_registry_bind(reg, name, &xdg_wm_base_interface, 1);
    else if (!strcmp(iface, zwp_linux_dmabuf_v1_interface.name) && version >= 3)
        /* Version 3: create_immed, and no feedback objects to answer. */
        dmabuf = wl_registry_bind(reg, name, &zwp_linux_dmabuf_v1_interface, 3);
    else if (!strcmp(iface, zxdg_decoration_manager_v1_interface.name))
        decorations = wl_registry_bind(reg, name, &zxdg_decoration_manager_v1_interface, 1);
}
static void reg_remove(void *data, struct wl_registry *reg, uint32_t name)
{
    (void)data; (void)reg; (void)name;
}
static const struct wl_registry_listener reg_listener = { .global = reg_global, .global_remove = reg_remove };

static void dmabuf_format(void *d, struct zwp_linux_dmabuf_v1 *z, uint32_t format)
{
    (void)d; (void)z; (void)format;
}
static void dmabuf_modifier(void *d, struct zwp_linux_dmabuf_v1 *z, uint32_t f, uint32_t hi, uint32_t lo)
{
    (void)d; (void)z; (void)f; (void)hi; (void)lo;
}
static const struct zwp_linux_dmabuf_v1_listener dmabuf_listener = {
    .format = dmabuf_format, .modifier = dmabuf_modifier,
};

/* A linear XRGB8888 dumb buffer filled with COLOUR, as a dma-buf fd. */
static int make_dmabuf(uint32_t *stride)
{
    int card = -1;
    char path[32];
    for (int n = 0; n < 8 && card < 0; n++) {
        snprintf(path, sizeof path, "/dev/dri/card%d", n);
        card = open(path, O_RDWR | O_CLOEXEC);
    }
    if (card < 0)
        fail("no /dev/dri/card*");
    struct drm_mode_create_dumb create = { .width = WIDTH, .height = HEIGHT, .bpp = 32 };
    if (drmIoctl(card, DRM_IOCTL_MODE_CREATE_DUMB, &create))
        fail("create dumb buffer");
    struct drm_mode_map_dumb map = { .handle = create.handle };
    if (drmIoctl(card, DRM_IOCTL_MODE_MAP_DUMB, &map))
        fail("map dumb buffer");
    uint8_t *pixels = mmap(NULL, create.size, PROT_READ | PROT_WRITE, MAP_SHARED, card, map.offset);
    if (pixels == MAP_FAILED)
        fail("mmap");
    for (uint32_t y = 0; y < HEIGHT; y++) {
        uint32_t *row = (uint32_t *)(pixels + (size_t)y * create.pitch);
        for (uint32_t x = 0; x < WIDTH; x++)
            row[x] = COLOUR;
    }
    munmap(pixels, create.size);
    int fd = -1;
    if (drmPrimeHandleToFD(card, create.handle, DRM_CLOEXEC | DRM_RDWR, &fd))
        fail("export dma-buf");
    *stride = create.pitch;
    return fd;
}

int main(void)
{
    struct wl_display *display = wl_display_connect(NULL);
    if (!display)
        fail("connect");
    struct wl_registry *registry = wl_display_get_registry(display);
    wl_registry_add_listener(registry, &reg_listener, NULL);
    wl_display_roundtrip(display);
    if (!compositor || !wm_base)
        fail("missing globals");
    if (!dmabuf)
        fail("no zwp_linux_dmabuf_v1 version 3 or later");
    xdg_wm_base_add_listener(wm_base, &wm_listener, NULL);
    zwp_linux_dmabuf_v1_add_listener(dmabuf, &dmabuf_listener, NULL);

    struct wl_surface *surface = wl_compositor_create_surface(compositor);
    struct xdg_surface *xdg = xdg_wm_base_get_xdg_surface(wm_base, surface);
    xdg_surface_add_listener(xdg, &xdg_listener, NULL);
    struct xdg_toplevel *top = xdg_surface_get_toplevel(xdg);
    xdg_toplevel_add_listener(top, &top_listener, NULL);
    xdg_toplevel_set_title(top, "eQuanticOS dmabuf probe");
    xdg_toplevel_set_app_id(top, "eqos-probe-dmabuf");
    /* The compositor draws the frame: the window is the content only. */
    if (!decorations)
        fail("no zxdg_decoration_manager_v1");
    struct zxdg_toplevel_decoration_v1 *decoration =
        zxdg_decoration_manager_v1_get_toplevel_decoration(decorations, top);
    zxdg_toplevel_decoration_v1_set_mode(decoration, ZXDG_TOPLEVEL_DECORATION_V1_MODE_SERVER_SIDE);
    wl_surface_commit(surface);
    while (!configured)
        if (wl_display_dispatch(display) < 0)
            fail("dispatch before configure");

    uint32_t stride = 0;
    int fd = make_dmabuf(&stride);
    struct zwp_linux_buffer_params_v1 *params = zwp_linux_dmabuf_v1_create_params(dmabuf);
    zwp_linux_buffer_params_v1_add(params, fd, 0, 0, stride, DRM_FORMAT_MOD_LINEAR >> 32,
                                   DRM_FORMAT_MOD_LINEAR & 0xffffffff);
    struct wl_buffer *buffer =
        zwp_linux_buffer_params_v1_create_immed(params, WIDTH, HEIGHT, DRM_FORMAT_XRGB8888, 0);
    zwp_linux_buffer_params_v1_destroy(params);
    close(fd);
    wl_surface_attach(surface, buffer, 0, 0);
    wl_surface_damage_buffer(surface, 0, 0, WIDTH, HEIGHT);
    wl_surface_commit(surface);
    /* A refused buffer is a protocol error: the roundtrip fails. */
    if (wl_display_roundtrip(display) < 0)
        fail("the compositor refused the dma-buf");
    printf("EQUANTICOS_DMABUF_SHOWN size=%dx%d\n", WIDTH, HEIGHT);
    fflush(stdout);

    while (!closed)
        if (wl_display_dispatch(display) < 0)
            fail("dispatch");
    printf("EQUANTICOS_DMABUF_CLOSED\n");
    return 0;
}
