// Private, single-threaded Wayland peer for the listener test. No listening socket.
#define _GNU_SOURCE
#include <assert.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/socket.h>
#include <unistd.h>
#include <stdlib.h>
#include <xkbcommon/xkbcommon.h>
#include <wayland-client.h>
#include <wayland-server.h>

static struct wl_display *server, *connection;
static struct wl_resource *surface, *seat, *keyboard, *pointer;
static struct wl_registry *host_registry;
static struct wl_compositor *host_compositor;
static struct wl_surface *host_surface;
static unsigned created, released;

static void create_surface(struct wl_client *client, struct wl_resource *resource, uint32_t id)
{
    assert(!surface);
    surface = wl_resource_create(client, &wl_surface_interface, wl_resource_get_version(resource), id);
    assert(surface);
    // No buffer, shell role or output. The client only needs a live surface reference.
}

static const struct wl_compositor_interface compositor_impl = { .create_surface = create_surface };

static void bind_compositor(struct wl_client *client, void *data, uint32_t version, uint32_t id)
{
    (void)data;
    struct wl_resource *resource = wl_resource_create(client, &wl_compositor_interface, version, id);
    assert(resource);
    wl_resource_set_implementation(resource, &compositor_impl, NULL, NULL);
}

static void host_global(void *data, struct wl_registry *registry, uint32_t name,
                        const char *interface, uint32_t version)
{
    (void)data;
    if (strcmp(interface, "wl_compositor") != 0)
        return;
    assert(version == 1 && !host_compositor);
    host_compositor = wl_registry_bind(registry, name, &wl_compositor_interface, 1);
    assert(host_compositor);
    host_surface = wl_compositor_create_surface(host_compositor);
    assert(host_surface);
}

static const struct wl_registry_listener host_listener = { .global = host_global };

void qa_focus(int enter)
{
    assert(keyboard && surface);
    uint32_t serial = wl_display_next_serial(server);
    if (enter) {
        struct wl_array held = {0};
        wl_keyboard_send_enter(keyboard, serial, surface, &held);
        wl_keyboard_send_modifiers(keyboard, serial, 0, 0, 0, 0);
    } else {
        wl_keyboard_send_leave(keyboard, serial, surface);
    }
}

static void release_keyboard(struct wl_client *client, struct wl_resource *resource)
{
    (void)client;
    assert(resource == keyboard);
    wl_resource_destroy(keyboard);
    keyboard = NULL;
    ++released;
}

static const struct wl_keyboard_interface keyboard_impl = { .release = release_keyboard };

// The compositor supplies one keymap with two groups over a real fd.
static void send_keymap(void)
{
    struct xkb_context *ctx = xkb_context_new(XKB_CONTEXT_NO_FLAGS);
    assert(ctx);
    const struct xkb_rule_names names = {
        .rules = "evdev", .model = "pc105", .layout = "us,de"
    };
    struct xkb_keymap *map = xkb_keymap_new_from_names(ctx, &names, XKB_KEYMAP_COMPILE_NO_FLAGS);
    assert(map);
    char *text = xkb_keymap_get_as_string(map, XKB_KEYMAP_FORMAT_TEXT_V1);
    assert(text);
    size_t size = strlen(text) + 1;
    assert(size <= 1024 * 1024);
    int fd = memfd_create("qa-seat-keymap", MFD_CLOEXEC);
    assert(fd >= 0 && write(fd, text, size) == (ssize_t)size);
    wl_keyboard_send_keymap(keyboard, WL_KEYBOARD_KEYMAP_FORMAT_XKB_V1, fd, size);
    close(fd);
    free(text);
    xkb_keymap_unref(map);
    xkb_context_unref(ctx);
}

void qa_key(uint32_t code, uint32_t state)
{
    assert(keyboard && surface);
    wl_keyboard_send_key(keyboard, wl_display_next_serial(server), 1, code, state);
}

void qa_group(uint32_t group)
{
    assert(keyboard && surface);
    wl_keyboard_send_modifiers(keyboard, wl_display_next_serial(server), 0, 0, 0, group);
}

void qa_over(int enter)
{
    assert(pointer && surface);
    uint32_t serial = wl_display_next_serial(server);
    if (enter)
        wl_pointer_send_enter(pointer, serial, surface, 0, 0);
    else
        wl_pointer_send_leave(pointer, serial, surface);
    wl_pointer_send_frame(pointer);
}

static void get_pointer(struct wl_client *client, struct wl_resource *resource, uint32_t id)
{
    assert(!pointer && seat == resource);
    pointer = wl_resource_create(client, &wl_pointer_interface, wl_resource_get_version(resource), id);
    assert(pointer);
    qa_over(1);
}

static void get_keyboard(struct wl_client *client, struct wl_resource *resource, uint32_t id)
{
    assert(resource == seat && !keyboard);
    keyboard = wl_resource_create(client, &wl_keyboard_interface, wl_resource_get_version(seat), id);
    assert(keyboard);
    ++created;
    wl_resource_set_implementation(keyboard, &keyboard_impl, NULL, NULL);
    send_keymap();
    wl_keyboard_send_repeat_info(keyboard, 0, 0);
    qa_focus(1);
}

static const struct wl_seat_interface seat_impl = { .get_keyboard = get_keyboard, .get_pointer = get_pointer };

void qa_capability(int present)
{
    assert(seat);
    wl_seat_send_capabilities(seat, WL_SEAT_CAPABILITY_POINTER | (present ? WL_SEAT_CAPABILITY_KEYBOARD : 0));
}

static void bind_seat(struct wl_client *client, void *data, uint32_t version, uint32_t id)
{
    (void)data;
    assert(!seat && version == 5);
    seat = wl_resource_create(client, &wl_seat_interface, version, id);
    assert(seat);
    wl_resource_set_implementation(seat, &seat_impl, NULL, NULL);
    wl_seat_send_name(seat, "private-seat");
    qa_capability(1);
}

struct wl_display *qa_open(void)
{
    int fd[2];
    assert(socketpair(AF_UNIX, SOCK_STREAM | SOCK_CLOEXEC, 0, fd) == 0);
    server = wl_display_create();
    assert(server && wl_client_create(server, fd[0]));
    connection = wl_display_connect_to_fd(fd[1]);
    assert(connection);
    assert(wl_global_create(server, &wl_compositor_interface, 1, NULL, bind_compositor));
    assert(wl_global_create(server, &wl_seat_interface, 5, NULL, bind_seat));
    host_registry = wl_display_get_registry(connection);
    assert(host_registry && wl_registry_add_listener(host_registry, &host_listener, NULL) == 0);
    return connection;
}

// One synchronous pass. Only the host reads the socket. Nothing dispatches either client queue.
void qa_transfer(void)
{
    assert(wl_display_flush(connection) >= 0);
    assert(wl_event_loop_dispatch(wl_display_get_event_loop(server), 0) == 0);
    wl_display_flush_clients(server);
    assert(wl_display_prepare_read(connection) == 0);
    assert(wl_display_read_events(connection) == 0);
}

void qa_host_dispatch(void)
{
    assert(!host_surface); // The listener's private poll left our own registry pending.
    assert(wl_display_dispatch_pending(connection) >= 0);
    assert(host_surface);
}

void qa_check_keyboard(unsigned gets, unsigned releases)
{
    assert(created == gets && released == releases);
}

void qa_hangup(void)
{
    wl_display_destroy_clients(server);
    assert(wl_display_prepare_read(connection) == 0);
    assert(wl_display_read_events(connection) < 0);
    assert(wl_display_get_error(connection) != 0);
}

void qa_close(struct wl_proxy *ptr, struct wl_proxy *keys, struct wl_proxy *seat_proxy, struct wl_proxy *registry,
              struct wl_event_queue *queue)
{
    // The peer has gone. Only destroy local proxies, without making new protocol requests.
    wl_proxy_destroy(ptr);
    wl_proxy_destroy(keys);
    wl_proxy_destroy(seat_proxy);
    wl_proxy_destroy(registry);
    wl_event_queue_destroy(queue);
    wl_proxy_destroy((struct wl_proxy *)host_surface);
    wl_compositor_destroy(host_compositor);
    wl_registry_destroy(host_registry);
    wl_display_disconnect(connection);
    wl_display_destroy(server);
}
