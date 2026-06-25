import { AppConfig } from '../types/config';

/**
 * Uygulamanın varsayılan ayarları.
 * Kullanıcı tüm bu değerleri ayarlar ekranından değiştirebilir.
 */
export const DEFAULT_CONFIG: AppConfig = {
    clientId: '1519661393048240170',
    activity: {
        name: 'Dominion Kingdom',
        largeImageKey: 'dominion_kingdom',
        details:
            'DMNKND, Valorant turnuvaları, eğlence etkinlikleri ve ödüllü organizasyonlarla dolu aktif bir oyun krallığı.',
        url: 'https://dmnknd.com/',
        state: "✨ Dominion Kingdom Shop'u ziyaret edin",
        stateUrl: 'https://shop.dmnknd.com/',
        startDate: '2019-12-01',
        buttons: [
            {
                id: '1',
                label: '💬 discord.gg/dmnknd',
                url: 'https://discord.gg/dmnknd',
            },
            {
                id: '2',
                label: '⚔️ dmnknd.com/turnuvalar',
                url: 'https://dmnknd.com/turnuvalar',
            },
        ],
    },
};

/** Discord RPC WebSocket port aralığı */
export const PORT_RANGE_START = 6463;
export const PORT_RANGE_END = 6472;

/** İzin verilen maksimum buton sayısı (Discord limiti) */
export const MAX_BUTTONS = 2;

/** Her port denemesi için maksimum bekleme süresi (ms) */
export const PORT_TIMEOUT = 3000;
