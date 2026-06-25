/* CommonJS bootstrap for Electron to load ESM main entry */
const path = require('path');
const { Client, ActivityType } = require("@xhayper/discord-rpc");

(async () => {
    const client = new Client({
        clientId: "1519661393048240170"
    });

    const date = new Date(2019, 11, 1, 0, 0, 0);
    const startTimestamp = Date.now() - date.getTime();

    client.on("ready", () => {
        client.user?.setActivity({
            name: 'Dominion Kingdom',
            largeImageKey: 'dominion_kingdom',
            details: 'DMNKND, Valorant turnuvaları, eğlence etkinlikleri ve ödüllü organizasyonlarla dolu aktif bir oyun krallığı.',
            url: 'https://dmnknd.com/',
            state: '✨ Dominion Kingdom Shop\'u ziyaret edin',
            stateUrl: 'https://shop.dmnknd.com/',

            startTimestamp,

            statusDisplayType: 0,
            buttons: [
                {
                    label: '💬 discord.gg/dmnknd',
                    url: 'https://discord.gg/dmnknd'
                },
                {
                    label: '⚔️ dmnknd.com/turnuvalar',
                    url: 'https://dmnknd.com/turnuvalar'
                }
            ]
        });
    });


    client.login().then(() => {
        console.log('Discord RPC connected');
    }).catch((err) => {
        console.error('Failed to connect Discord RPC:', err);
    })
})();
