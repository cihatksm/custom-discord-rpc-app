/**
 * Discord RPC uygulaması için tip tanımlamaları.
 * Tüm özelleştirilebilir alanlar burada toplanmıştır.
 */

export interface ButtonConfig {
    id: string;
    label: string;
    url: string;
}

export interface ActivityConfig {
    /** Discord profilinde gösterilecek oyun/uygulama adı */
    name: string;
    /** Discord Developer Portal'da yüklenen büyük resmin asset key'i */
    largeImageKey: string;
    /** Büyük resmin altındaki ana açıklama satırı */
    details: string;
    /** Detay satırına tıklandığında gidilecek URL (Discord istemcisinde gösterilmez) */
    url: string;
    /** İkinci açıklama satırı */
    state: string;
    /** State satırına tıklandığında gidilecek URL */
    stateUrl: string;
    /** "Şu kadar süredir oynuyor" için başlangıç tarihi (ISO format: YYYY-MM-DD) */
    startDate: string;
    /** En fazla 2 buton */
    buttons: ButtonConfig[];
}

export interface AppConfig {
    /** Discord Developer Portal'dan alınan Application Client ID */
    clientId: string;
    /** Rich Presence aktivite ayarları */
    activity: ActivityConfig;
}

export interface RPCStatus {
    connected: boolean;
    error: string | null;
    user: {
        username: string;
        discriminator: string;
        avatar?: string;
    } | null;
}
