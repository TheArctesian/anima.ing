#import <UIKit/UIKit.h>
#include <stdatomic.h>

// Epoch zero is never active. A consent grant cannot survive a background trip.
static _Atomic uint64_t active;
static uint64_t generation;
static void changed(void) {
    UIApplication *app = UIApplication.sharedApplication;
    NSProcessInfo *info = NSProcessInfo.processInfo;
    BOOL ready = app.applicationState == UIApplicationStateActive &&
        info.thermalState < NSProcessInfoThermalStateSerious && !info.lowPowerModeEnabled;
    if (!ready) atomic_store(&active, 0);
    else if (!atomic_load(&active)) atomic_store(&active, ++generation);
}

void watchForeground(void) {
    static dispatch_once_t once;
    dispatch_once(&once, ^{
        dispatch_async(dispatch_get_main_queue(), ^{
            NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
            for (NSString *name in @[UIApplicationDidBecomeActiveNotification,
                    NSProcessInfoThermalStateDidChangeNotification,
                    NSProcessInfoPowerStateDidChangeNotification]) {
                [center addObserverForName:name object:nil queue:NSOperationQueue.mainQueue
                    usingBlock:^(NSNotification *note) { changed(); }];
            }
            [center addObserverForName:UIApplicationWillResignActiveNotification object:nil
                queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) {
                    atomic_store(&active, 0);
                }];
            changed();
        });
    });
}
uint64_t foregroundEpoch(void) { return atomic_load(&active); }
