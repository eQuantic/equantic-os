/*
 * eqos-probe-gl: proves that a Wayland client can draw with EGL and OpenGL ES
 * in its own window, and receive a click.
 *
 * Opens a 320x200 window, clears it to eQuantic's interactive blue with
 * OpenGL ES, and waits for a pointer button press on it. Prints
 *
 *   EQUANTICOS_GL_SHOWN renderer=<GL_RENDERER> linux-dmabuf=<yes|no> alpha=<bits> visual=<fourcc> drawn=#rrggbbaa
 *   EQUANTICOS_GL_CLICK button=272 x=160 y=100
 *
 * and exits 0 on the press, or prints EQUANTICOS_GL_FAIL and exits 1. It asks
 * the compositor for its frame through xdg-decoration. The colour is part of
 * the boot test's contract (images/desktop/image.toml).
 * alpha and visual describe the EGL config it drew with (visual is the DRM
 * fourcc of the buffers the compositor gets), and drawn is the pixel read
 * back from the middle of the window before the swap: what the client drew,
 * whatever the compositor then shows.
 */
#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <GLES2/gl2.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <wayland-client.h>
#include <wayland-egl.h>
#include "xdg-decoration-unstable-v1-client-protocol.h"
#include "xdg-shell-client-protocol.h"

#define WIDTH 320
#define HEIGHT 200
/* #1f6fd1 */
#define RED (0x1f / 255.0f)
#define GREEN (0x6f / 255.0f)
#define BLUE (0xd1 / 255.0f)
/* How long to wait for the click, in seconds. */
#define PATIENCE 120

static struct wl_compositor *compositor;
static struct xdg_wm_base *wm_base;
static struct zxdg_decoration_manager_v1 *decorations;
static struct wl_seat *seat;
static int has_dmabuf;
static int configured, clicked, closed;
static unsigned click_button;
static double pointer_x, pointer_y;

static void fail(const char *why)
{
    printf("EQUANTICOS_GL_FAIL %s\n", why);
    fflush(stdout);
    exit(1);
}

static void on_alarm(int sig)
{
    (void)sig;
    fail("timeout: no click");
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

static void ptr_enter(void *d, struct wl_pointer *p, uint32_t serial, struct wl_surface *s, wl_fixed_t x, wl_fixed_t y)
{
    (void)d; (void)p; (void)serial; (void)s;
    pointer_x = wl_fixed_to_double(x);
    pointer_y = wl_fixed_to_double(y);
}
static void ptr_leave(void *d, struct wl_pointer *p, uint32_t serial, struct wl_surface *s)
{
    (void)d; (void)p; (void)serial; (void)s;
}
static void ptr_motion(void *d, struct wl_pointer *p, uint32_t time, wl_fixed_t x, wl_fixed_t y)
{
    (void)d; (void)p; (void)time;
    pointer_x = wl_fixed_to_double(x);
    pointer_y = wl_fixed_to_double(y);
}
static void ptr_button(void *d, struct wl_pointer *p, uint32_t serial, uint32_t time, uint32_t button, uint32_t state)
{
    (void)d; (void)p; (void)serial; (void)time;
    if (state == WL_POINTER_BUTTON_STATE_PRESSED) {
        clicked = 1;
        click_button = button;
    }
}
static void ptr_axis(void *d, struct wl_pointer *p, uint32_t time, uint32_t axis, wl_fixed_t value)
{
    (void)d; (void)p; (void)time; (void)axis; (void)value;
}
static const struct wl_pointer_listener ptr_listener = {
    .enter = ptr_enter, .leave = ptr_leave, .motion = ptr_motion, .button = ptr_button, .axis = ptr_axis,
};

static void reg_global(void *data, struct wl_registry *reg, uint32_t name, const char *iface, uint32_t version)
{
    (void)data;
    if (!strcmp(iface, wl_compositor_interface.name))
        compositor = wl_registry_bind(reg, name, &wl_compositor_interface, version < 4 ? version : 4);
    else if (!strcmp(iface, xdg_wm_base_interface.name))
        wm_base = wl_registry_bind(reg, name, &xdg_wm_base_interface, 1);
    else if (!strcmp(iface, wl_seat_interface.name))
        /* Version 1: the pointer events this probe handles are all there is. */
        seat = wl_registry_bind(reg, name, &wl_seat_interface, 1);
    else if (!strcmp(iface, "zwp_linux_dmabuf_v1"))
        has_dmabuf = 1;
    else if (!strcmp(iface, zxdg_decoration_manager_v1_interface.name))
        decorations = wl_registry_bind(reg, name, &zxdg_decoration_manager_v1_interface, 1);
}
static void reg_remove(void *data, struct wl_registry *reg, uint32_t name)
{
    (void)data; (void)reg; (void)name;
}
static const struct wl_registry_listener reg_listener = { .global = reg_global, .global_remove = reg_remove };

int main(void)
{
    signal(SIGALRM, on_alarm);
    alarm(PATIENCE);

    struct wl_display *display = wl_display_connect(NULL);
    if (!display)
        fail("connect");
    struct wl_registry *registry = wl_display_get_registry(display);
    wl_registry_add_listener(registry, &reg_listener, NULL);
    wl_display_roundtrip(display);
    if (!compositor || !wm_base || !seat)
        fail("missing globals");
    xdg_wm_base_add_listener(wm_base, &wm_listener, NULL);
    wl_pointer_add_listener(wl_seat_get_pointer(seat), &ptr_listener, NULL);

    struct wl_surface *surface = wl_compositor_create_surface(compositor);
    struct xdg_surface *xdg = xdg_wm_base_get_xdg_surface(wm_base, surface);
    xdg_surface_add_listener(xdg, &xdg_listener, NULL);
    struct xdg_toplevel *top = xdg_surface_get_toplevel(xdg);
    xdg_toplevel_add_listener(top, &top_listener, NULL);
    xdg_toplevel_set_title(top, "eQuanticOS GL probe");
    xdg_toplevel_set_app_id(top, "eqos-probe-gl");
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

    EGLDisplay egl = eglGetPlatformDisplay(EGL_PLATFORM_WAYLAND_KHR, display, NULL);
    if (egl == EGL_NO_DISPLAY || !eglInitialize(egl, NULL, NULL))
        fail("eglInitialize");
    if (!eglBindAPI(EGL_OPENGL_ES_API))
        fail("eglBindAPI");
    const EGLint config_attrs[] = {
        EGL_SURFACE_TYPE, EGL_WINDOW_BIT, EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
        EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_NONE,
    };
    EGLConfig config;
    EGLint count = 0;
    if (!eglChooseConfig(egl, config_attrs, &config, 1, &count) || count < 1)
        fail("eglChooseConfig");
    const EGLint context_attrs[] = { EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE };
    EGLContext context = eglCreateContext(egl, config, EGL_NO_CONTEXT, context_attrs);
    if (context == EGL_NO_CONTEXT)
        fail("eglCreateContext");
    struct wl_egl_window *window = wl_egl_window_create(surface, WIDTH, HEIGHT);
    EGLSurface egl_surface = eglCreatePlatformWindowSurface(egl, config, window, NULL);
    if (egl_surface == EGL_NO_SURFACE)
        fail("eglCreatePlatformWindowSurface");
    if (!eglMakeCurrent(egl, egl_surface, egl_surface, context))
        fail("eglMakeCurrent");
    eglSwapInterval(egl, 0);

    glViewport(0, 0, WIDTH, HEIGHT);
    glClearColor(RED, GREEN, BLUE, 1.0f);
    glClear(GL_COLOR_BUFFER_BIT);
    unsigned char drawn[4] = { 0 };
    glReadPixels(WIDTH / 2, HEIGHT / 2, 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, drawn);
    EGLint alpha = -1, visual = 0;
    eglGetConfigAttrib(egl, config, EGL_ALPHA_SIZE, &alpha);
    eglGetConfigAttrib(egl, config, EGL_NATIVE_VISUAL_ID, &visual);
    if (!eglSwapBuffers(egl, egl_surface))
        fail("eglSwapBuffers");
    printf("EQUANTICOS_GL_SHOWN renderer=%s linux-dmabuf=%s alpha=%d visual=%.4s drawn=#%02x%02x%02x%02x\n",
           (const char *)glGetString(GL_RENDERER), has_dmabuf ? "yes" : "no", alpha, (const char *)&visual,
           drawn[0], drawn[1], drawn[2], drawn[3]);
    fflush(stdout);

    while (!clicked) {
        if (closed)
            fail("window closed");
        if (wl_display_dispatch(display) < 0)
            fail("dispatch");
    }
    printf("EQUANTICOS_GL_CLICK button=%u x=%.0f y=%.0f\n", click_button, pointer_x, pointer_y);
    fflush(stdout);
    return 0;
}
