import { AppConfig, RPCStatus, ActivityConfig } from '../types/config';
import {
    PORT_RANGE_START,
    PORT_RANGE_END,
    PORT_TIMEOUT,
} from '../config/defaults';

type StatusListener = (status: RPCStatus) => void;

/**
 * Discord Rich Presence servisi.
 * Node.js bağımlılığı olmadan, React Native'in yerleşik WebSocket'i
 * ile Discord RPC protokolünü doğrudan konuşur.
 *
 * Protokol akışı:
 * 1. ws://127.0.0.1:{port}/?v=1&client_id={clientId} adresine bağlan
 * 2. Sunucudan DISPATCH/READY olayını bekle
 * 3. SET_ACTIVITY komutu ile aktiviteyi gönder
 *
 * Tüm clientId ve aktivite detayları kullanıcı tarafından
 * özelleştirilebilir.
 */
export class DiscordRPCService {
    private ws: WebSocket | null = null;
    private clientId: string = '';
    private nonce: number = 0;
    private status: RPCStatus = {
        connected: false,
        error: null,
        user: null,
    };
    private listeners: Set<StatusListener> = new Set();
    private currentConfig: AppConfig | null = null;

    // ─── Durum yönetimi ───────────────────────────────────────

    /** Durum değişikliklerini dinle. Geriye unsubscribe fonksiyonu döner. */
    onStatusChange(listener: StatusListener): () => void {
        this.listeners.add(listener);
        // Hemen mevcut durumu gönder
        listener({ ...this.status });
        return () => {
            this.listeners.delete(listener);
        };
    }

    getStatus(): RPCStatus {
        return { ...this.status };
    }

    private emitStatus(): void {
        const snapshot = { ...this.status };
        this.listeners.forEach((fn) => fn(snapshot));
    }

    // ─── Bağlantı ─────────────────────────────────────────────

    /**
     * Discord'a bağlan ve Rich Presence'ı başlat.
     * config.clientId ve config.activity tamamen kullanıcı ayarlarından gelir.
     */
    async connect(config: AppConfig): Promise<void> {
        // Önce varsa eski bağlantıyı temizle
        this.disconnect();

        this.clientId = config.clientId;
        this.currentConfig = config;

        // Discord'un RPC portunu bul
        for (let port = PORT_RANGE_START; port <= PORT_RANGE_END; port++) {
            try {
                await this.tryPort(port);
                return; // Başarılı
            } catch {
                continue; // Sonraki portu dene
            }
        }

        // Hiçbir porta bağlanılamadı
        this.status = {
            connected: false,
            error:
                'Discord bulunamadı. Lütfen Discord\'un açık olduğundan ve "Ayarlar > Oyun Etkinliği"nin etkin olduğundan emin olun.',
            user: null,
        };
        this.emitStatus();
    }

    /** Belirli bir porta bağlanmayı dene */
    private tryPort(port: number): Promise<void> {
        return new Promise((resolve, reject) => {
            const url = `ws://127.0.0.1:${port}/?v=1&client_id=${this.clientId}`;
            let ws: WebSocket;
            let settled = false;

            const finish = (err?: Error) => {
                if (settled) return;
                settled = true;
                clearTimeout(timeout);
                if (err) {
                    ws?.close();
                    reject(err);
                } else {
                    resolve();
                }
            };

            const timeout = setTimeout(() => {
                finish(new Error('timeout'));
            }, PORT_TIMEOUT);

            try {
                ws = new WebSocket(url);
            } catch (e) {
                finish(new Error('websocket error'));
                return;
            }

            ws.onopen = () => {
                // Bağlantı açıldı, READY olayını bekliyoruz
            };

            ws.onmessage = (event: WebSocketMessageEvent) => {
                try {
                    const data = JSON.parse(event.data as string);

                    if (data.cmd === 'DISPATCH' && data.evt === 'READY') {
                        // Bağlantı başarılı!
                        this.ws = ws;
                        this.setupHandlers();
                        this.status = {
                            connected: true,
                            error: null,
                            user: {
                                username: data.data?.user?.username || 'Bilinmiyor',
                                discriminator: data.data?.user?.discriminator || '0',
                                avatar: data.data?.user?.avatar || undefined,
                            },
                        };
                        this.emitStatus();

                        // Aktiviteyi hemen gönder
                        if (this.currentConfig) {
                            this.setActivity(this.currentConfig.activity);
                        }

                        finish();
                    }
                } catch {
                    // JSON parse hatası, devam et
                }
            };

            ws.onerror = () => {
                finish(new Error('connection failed'));
            };

            ws.onclose = () => {
                // Eğer bu ws bizim aktif ws'imiz ise durumu güncelle
                if (this.ws === ws) {
                    this.ws = null;
                    this.status = { ...this.status, connected: false };
                    this.emitStatus();
                }
                finish(new Error('closed'));
            };
        });
    }

    /** Aktif WebSocket için mesaj ve kapanma dinleyicilerini kur */
    private setupHandlers(): void {
        if (!this.ws) return;

        this.ws.onmessage = (event: WebSocketMessageEvent) => {
            try {
                const data = JSON.parse(event.data as string);

                // DISPATCH olaylarını işle
                if (data.cmd === 'DISPATCH') {
                    switch (data.evt) {
                        case 'ACTIVITY_JOIN':
                            // Kullanıcı aktiviteye katılmak istedi
                            break;
                        case 'ACTIVITY_SPECTATE':
                            break;
                        case 'ACTIVITY_JOIN_REQUEST':
                            break;
                        default:
                            break;
                    }
                }
            } catch {
                // ignore
            }
        };

        this.ws.onclose = () => {
            this.ws = null;
            this.status = {
                connected: false,
                error: 'Discord bağlantısı kapandı.',
                user: this.status.user,
            };
            this.emitStatus();
        };

        this.ws.onerror = () => {
            this.status = {
                connected: false,
                error: 'Bağlantı hatası oluştu.',
                user: this.status.user,
            };
            this.emitStatus();
        };
    }

    // ─── Aktivite yönetimi ────────────────────────────────────

    /**
     * Discord'da gösterilecek aktiviteyi güncelle.
     * activity parametresi kullanıcının özelleştirdiği tüm alanları içerir.
     */
    async setActivity(activity: ActivityConfig): Promise<void> {
        if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
            console.warn('WebSocket bağlı değil, aktivite gönderilemedi.');
            return;
        }

        const startDate = new Date(activity.startDate);
        const startTimestamp = isNaN(startDate.getTime())
            ? Date.now()
            : Date.now() - startDate.getTime();

        const nonce = String(++this.nonce);

        const payload = {
            cmd: 'SET_ACTIVITY',
            args: {
                pid: 1,
                activity: {
                    name: activity.name || undefined,
                    type: 0, // 0 = Playing
                    url: activity.url || undefined,
                    details: activity.details || undefined,
                    state: activity.state || undefined,
                    assets: {
                        large_image: activity.largeImageKey || undefined,
                    },
                    timestamps: {
                        start: startTimestamp,
                    },
                    buttons: activity.buttons
                        .filter((b) => b.label.trim() && b.url.trim())
                        .slice(0, 2)
                        .map((b) => ({
                            label: b.label,
                            url: b.url,
                        })),
                },
            },
            nonce,
        };

        try {
            this.ws.send(JSON.stringify(payload));
        } catch (e) {
            console.error('SET_ACTIVITY gönderilirken hata:', e);
        }
    }

    // ─── Bağlantıyı kesme ─────────────────────────────────────

    /** Discord RPC bağlantısını sonlandır */
    disconnect(): void {
        if (this.ws) {
            this.ws.onclose = null; // cleanup handler'ı temizle
            this.ws.onerror = null;
            this.ws.onmessage = null;
            this.ws.close();
            this.ws = null;
        }
        this.status = {
            connected: false,
            error: null,
            user: null,
        };
        this.emitStatus();
    }

    /** Servisin aktif olup olmadığını kontrol et */
    get isConnected(): boolean {
        return this.status.connected;
    }
}

/** Singleton instance — uygulama genelinde tek bir RPC bağlantısı */
export const discordRPC = new DiscordRPCService();
