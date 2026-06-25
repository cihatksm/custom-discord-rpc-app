import React from 'react';
import { View, Text, StyleSheet, TouchableOpacity } from 'react-native';
import { RPCStatus } from '../types/config';

interface Props {
    status: RPCStatus;
    onConnect: () => void;
    onDisconnect: () => void;
    connecting: boolean;
}

/**
 * Discord RPC bağlantı durumunu gösteren kart bileşeni.
 * Bağlı/bağlantısız durumuna göre farklı renk ve buton gösterir.
 */
export const StatusCard: React.FC<Props> = ({
    status,
    onConnect,
    onDisconnect,
    connecting,
}) => {
    const isConnected = status.connected;

    return (
        <View style={[styles.card, isConnected ? styles.cardConnected : styles.cardDisconnected]}>
            {/* Durum göstergesi */}
            <View style={styles.statusRow}>
                <View
                    style={[
                        styles.statusDot,
                        isConnected ? styles.dotConnected : styles.dotDisconnected,
                    ]}
                />
                <Text style={styles.statusText}>
                    {connecting
                        ? 'Bağlanıyor...'
                        : isConnected
                            ? 'Discord\'a Bağlı'
                            : 'Bağlı Değil'}
                </Text>
            </View>

            {/* Hata mesajı */}
            {status.error && !isConnected && (
                <View style={styles.errorBox}>
                    <Text style={styles.errorText}>{status.error}</Text>
                </View>
            )}

            {/* Kullanıcı bilgisi */}
            {isConnected && status.user && (
                <View style={styles.userInfo}>
                    <View style={styles.avatar}>
                        <Text style={styles.avatarText}>
                            {status.user.username.charAt(0).toUpperCase()}
                        </Text>
                    </View>
                    <View>
                        <Text style={styles.username}>{status.user.username}</Text>
                        <Text style={styles.discriminator}>
                            #{status.user.discriminator}
                        </Text>
                    </View>
                </View>
            )}

            {/* Bağlan/kes butonu */}
            <TouchableOpacity
                style={[
                    styles.button,
                    isConnected ? styles.disconnectButton : styles.connectButton,
                ]}
                onPress={isConnected ? onDisconnect : onConnect}
                disabled={connecting}
                activeOpacity={0.8}
            >
                <Text style={styles.buttonText}>
                    {connecting
                        ? '⏳ Bağlanıyor...'
                        : isConnected
                            ? '🔌 Bağlantıyı Kes'
                            : '🔗 Discord\'a Bağlan'}
                </Text>
            </TouchableOpacity>
        </View>
    );
};

const styles = StyleSheet.create({
    card: {
        borderRadius: 16,
        padding: 20,
        marginBottom: 16,
        borderWidth: 1,
    },
    cardConnected: {
        backgroundColor: '#1a3a2a',
        borderColor: '#57f287',
    },
    cardDisconnected: {
        backgroundColor: '#2f3136',
        borderColor: '#40444b',
    },
    statusRow: {
        flexDirection: 'row',
        alignItems: 'center',
        marginBottom: 12,
    },
    statusDot: {
        width: 12,
        height: 12,
        borderRadius: 6,
        marginRight: 10,
    },
    dotConnected: {
        backgroundColor: '#57f287',
        shadowColor: '#57f287',
        shadowOffset: { width: 0, height: 0 },
        shadowOpacity: 0.6,
        shadowRadius: 6,
        elevation: 4,
    },
    dotDisconnected: {
        backgroundColor: '#ed4245',
    },
    statusText: {
        color: '#ffffff',
        fontSize: 18,
        fontWeight: '700',
    },
    errorBox: {
        backgroundColor: 'rgba(237, 66, 69, 0.15)',
        borderRadius: 8,
        padding: 12,
        marginBottom: 12,
        borderLeftWidth: 3,
        borderLeftColor: '#ed4245',
    },
    errorText: {
        color: '#f38688',
        fontSize: 13,
        lineHeight: 18,
    },
    userInfo: {
        flexDirection: 'row',
        alignItems: 'center',
        marginBottom: 16,
        paddingVertical: 8,
    },
    avatar: {
        width: 44,
        height: 44,
        borderRadius: 22,
        backgroundColor: '#5865f2',
        justifyContent: 'center',
        alignItems: 'center',
        marginRight: 12,
    },
    avatarText: {
        color: '#ffffff',
        fontSize: 20,
        fontWeight: '800',
    },
    username: {
        color: '#ffffff',
        fontSize: 16,
        fontWeight: '600',
    },
    discriminator: {
        color: '#b9bbbe',
        fontSize: 13,
    },
    button: {
        paddingVertical: 14,
        borderRadius: 12,
        alignItems: 'center',
        justifyContent: 'center',
    },
    connectButton: {
        backgroundColor: '#5865f2',
    },
    disconnectButton: {
        backgroundColor: '#ed4245',
    },
    buttonText: {
        color: '#ffffff',
        fontSize: 15,
        fontWeight: '700',
    },
});
