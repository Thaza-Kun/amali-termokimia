// Source: ui/templates/sw.js -> public/sw.js (rendered by ui/build.rs).
const CACHE_NAME = 'amali-termokimia-v0.1.2';
const BASE_PATH = '/amali-termokimia';
const STATIC_ASSETS = [
    BASE_PATH + '/',
    BASE_PATH + '/index.html',
    BASE_PATH + '/ui.js',
    BASE_PATH + '/ui_bg.wasm',
    BASE_PATH + '/manifest.json',
    BASE_PATH + '/icon.svg',
    BASE_PATH + '/icon-72.png',
    BASE_PATH + '/icon-96.png',
    BASE_PATH + '/icon-128.png',
    BASE_PATH + '/icon-144.png',
    BASE_PATH + '/icon-152.png',
    BASE_PATH + '/icon-192.png',
    BASE_PATH + '/icon-384.png',
    BASE_PATH + '/icon-512.png',
    BASE_PATH + '/assets/card-calorimeter.svg',
    BASE_PATH + '/assets/card-stirrer.svg',
    BASE_PATH + '/assets/calorimeter.svg',
    BASE_PATH + '/assets/calorimeter-liquid.svg',
    BASE_PATH + '/assets/thermometer.svg',
    BASE_PATH + '/assets/stirrer.svg',
    BASE_PATH + '/assets/pour-cup.svg',
    BASE_PATH + '/assets/pour-spoon.svg'
];

self.addEventListener('install', (event) => {
    event.waitUntil(
        caches.open(CACHE_NAME)
            .then((cache) => cache.addAll(STATIC_ASSETS))
            .then(() => self.skipWaiting())
    );
});

self.addEventListener('activate', (event) => {
    event.waitUntil(
        caches.keys()
            .then((cacheNames) => {
                return Promise.all(
                    cacheNames
                        .filter((name) => name !== CACHE_NAME)
                        .map((name) => caches.delete(name))
                );
            })
            .then(() => self.clients.claim())
    );
});

self.addEventListener('fetch', (event) => {
    if (event.request.method !== 'GET') {
        return;
    }

    event.respondWith(
        caches.match(event.request)
            .then((cachedResponse) => {
                if (cachedResponse) {
                    return cachedResponse;
                }

                return fetch(event.request)
                    .then((response) => {
                        if (!response || response.status !== 200 || response.type !== 'basic') {
                            return response;
                        }

                        const responseToCache = response.clone();
                        caches.open(CACHE_NAME)
                            .then((cache) => {
                                cache.put(event.request, responseToCache);
                            });

                        return response;
                    })
                    .catch(() => {
                        // Only fall back to the app shell for navigation requests.
                        // Asset/XHR/wasm failures must propagate so the browser
                        // reports a real error instead of serving index.html as
                        // the payload (which breaks WASM instantiation and loops).
                        const accept = event.request.headers.get('accept') || '';
                        if (accept.includes('text/html') || event.request.mode === 'navigate') {
                            return caches.match(BASE_PATH + '/index.html');
                        }
                        throw new Error('Network request failed and no cache match');
                    });
            })
    );
});

self.addEventListener('message', (event) => {
    if (event.data === 'skipWaiting') {
        self.skipWaiting();
    }
});
