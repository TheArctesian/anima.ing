#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>

typedef void (*anima_press)(uint32_t key, uint32_t press);

enum { DOWN = 0, UP = 1, ABANDONED = 2 };
enum { SIGNATURE = 'Anma', RIGHT_COMMAND = 54, RIGHT_COMMAND_FLAG = 0x10 };

// Each function here runs on the main thread, where macOS gives these events.
static anima_press told;

static OSStatus pressed(EventHandlerCallRef next, EventRef event, void *context) {
    (void)next, (void)context;
    EventHotKeyID key;
    if (GetEventParameter(event, kEventParamDirectObject, typeEventHotKeyID, NULL, sizeof(key), NULL, &key) != noErr ||
        key.signature != SIGNATURE) {
        return eventNotHandledErr;
    }
    told(key.id, GetEventKind(event) == kEventHotKeyPressed ? DOWN : UP);
    return noErr;
}

// NULL when a different application has the key.
void *anima_key_take(uint32_t key, uint32_t code, bool option, anima_press each) {
    static EventHandlerRef handler;
    told = each;
    if (handler == NULL) {
        const EventTypeSpec kinds[] = {{kEventClassKeyboard, kEventHotKeyPressed}, {kEventClassKeyboard, kEventHotKeyReleased}};
        if (InstallEventHandler(GetEventDispatcherTarget(), pressed, 2, kinds, NULL, &handler) != noErr) {
            return NULL;
        }
    }
    EventHotKeyRef taken = NULL;
    EventHotKeyID name = {.signature = SIGNATURE, .id = key};
    OSStatus status = RegisterEventHotKey(code, option ? optionKey : 0, name, GetEventDispatcherTarget(), kEventHotKeyExclusive, &taken);
    return status == noErr ? taken : NULL;
}

void anima_key_give_back(void *taken) {
    UnregisterEventHotKey(taken);
}

// A modifier key alone is no shortcut for macOS, so the events of the whole computer are watched. macOS gives them only
// with the Accessibility permission. Only the change of this one key goes on: no other key is read or kept.
void *anima_right_command_watch(uint32_t key, anima_press each) {
    told = each;
    __block BOOL held = NO;
    void (^seen)(NSEvent *) = ^(NSEvent *event) {
      if (event.type == NSEventTypeFlagsChanged && event.keyCode == RIGHT_COMMAND) {
          BOOL down = (event.modifierFlags & RIGHT_COMMAND_FLAG) != 0;
          if (down != held) {
              held = down;
              told(key, down ? DOWN : UP);
          }
      } else if (event.type == NSEventTypeKeyDown && held) {
          // The key is a part of a shortcut, for example Command and C.
          held = NO;
          told(key, ABANDONED);
      }
    };
    NSEventMask mask = NSEventMaskFlagsChanged | NSEventMaskKeyDown;
    id elsewhere = [NSEvent addGlobalMonitorForEventsMatchingMask:mask handler:seen];
    id here = [NSEvent addLocalMonitorForEventsMatchingMask:mask
                                                    handler:^NSEvent *(NSEvent *event) {
                                                      seen(event);
                                                      return event;
                                                    }];
    if (elsewhere == nil || here == nil) {
        if (elsewhere != nil) [NSEvent removeMonitor:elsewhere];
        if (here != nil) [NSEvent removeMonitor:here];
        return NULL;
    }
    return (void *)CFBridgingRetain(@[ elsewhere, here ]);
}

void anima_right_command_leave(void *watching) {
    NSArray *monitors = CFBridgingRelease(watching);
    for (id monitor in monitors) {
        [NSEvent removeMonitor:monitor];
    }
}

bool anima_accessibility_allowed(void) {
    return AXIsProcessTrusted();
}
