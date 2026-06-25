import React, { useEffect, useState, useCallback } from 'react';
import {
    View,
    Text,
    StyleSheet,
    ScrollView,
    Alert,
    ActivityIndicator,
} from 'react-native';
import { StatusCard } from '../components/StatusCard';
import { discordRPC } from '../services/DiscordRPC';
import { ConfigStorage } from '../services/ConfigStorage';
import { AppConfig, RPCStatus } from '../types/config';

/**
 * Ana ekran — Discord RPC bağlantı durumunu gösterir,
 * kullanıcının bağlanma/kesme işlemlerini yönetir.
 */
export const HomeScreen: React.FC = () => {
    const [status, setStatus] = useState<RPCStatus>(discordRPC.getStatus());
    const [config, setConfig] = useState<AppConfig | null>(null);
    const [connecting, setConnecting] = useState(false);

    // Durum değişikliklerini dinle
    useEffect(() => {
        const unsubscribe = discordRPC.onStatusChange(setStatus);
        return unsubscribe;
    }, []);

    // Ayarları yükle
    useEffect(() => {
        ConfigStorage.load().then(setConfig);
    }, []);

    // Bağlan
    const handleConnect = useCallback(async () => {
        if (!config) {
            Alert.alert('Hata', 'Ayarlar henüz yüklenmedi.');
            return;
        }

        if (!config.clientId.trim()) {
            Alert.alert(
                'Client ID Gerekli',
                'Lütfen önce Ayarlar sekmesinden bir Discord Client ID girin.',
            );
            return;
        }

        setConnecting(true);
        try {
            await discordRPC.connect(config);
        } catch (e: any) {
            Alert.alert('Bağlantı Hatası', e.message || 'Bilinmeyen bir hata oluştu.');
        } finally {
            setConnecting(false);
        }
    }, [config]);

    // Bağlantıyı kes
    const handleDisconnect = useCallback(() => {
        discordRPC.disconnect();
    }, []);

    // Mevcut aktivitenin önizlemesini göster
    const activity = config?.activity;

    return (
        <ScrollView
            style={styles.container}
            contentContainerStyle={styles.content}
            showsVerticalScrollIndicator={false}
        >
            {/* Başlık */}
            <View style={styles.header}>
                <Text style={styles.title}>DMNKND RPC</Text>
                <Text style={styles.subtitle}>Discord Rich Presence Yöneticisi</Text>
            </View>

            {/* Durum Kartı */}
            <StatusCard
                status={status}
                onConnect={handleConnect}
                onDisconnect={handleDisconnect}
                connecting={connecting}
            />

            {/* Aktivite Önizleme */}
            {activity && (
                <View style={styles.previewCard}>
                    <Text style={styles.previewTitle}>📋 Mevcut Aktivite</Text>

                    <PreviewRow label="Client ID" value={config?.clientId || ''} mono />
                    <PreviewRow label="Oyun Adı" value={activity.name} />
                    <PreviewRow label="Resim Key" value={activity.largeImageKey} mono />
                    <PreviewRow label="Detay" value={activity.details} />
                    <PreviewRow label="URL" value={activity.url || '-'} />
                    <PreviewRow label="Durum" value={activity.state} />
                    <PreviewRow label="Durum URL" value={activity.stateUrl || '-'} />
                    <PreviewRow label="Başlangıç" value={activity.startDate} />

                    {activity.buttons.length > 0 && (
                        <View style={styles.buttonsPreview}>
                            <Text style={styles.previewLabel}>Butonlar</Text>
                            {activity.buttons.map((btn, i) => (
                                <View key={btn.id} style={styles.buttonItem}>
                                    <Text style={styles.buttonIndex}>{i + 1}.</Text>
                                    <View style={styles.buttonInfo}>
                                        <Text style={styles.buttonLabel}>{btn.label || '(boş)'}</Text>
                                        <Text style={styles.buttonUrl}>{btn.url || '(boş)'}</Text>
                                    </View>
                                </View>
                            ))}
                        </View>
                    )}
                </View>
            )}

            {/* Bilgi notu */}
            <View style={styles.infoBox}>
                <Text style={styles.infoTitle}>💡 Nasıl Kullanılır?</Text>
                <Text style={styles.infoText}>
                    1. Discord uygulamasının açık olduğundan emin olun.{'\n'}
                    2. Discord Ayarları → Oyun Etkinliği → "Oyun etkinliğini göster" açık olmalı.{'\n'}
                    3. Ayarlar sekmesinden Client ID ve aktivite bilgilerini kişiselleştirin.{'\n'}
                    4. "Discord'a Bağlan" butonuna tıklayın.{'\n'}
                    5. Discord profilinizde etkinlik görünecektir.
                </Text>
            </View>
        </ScrollView>
    );
};

/** Önizleme satırı */
const PreviewRow: React.FC<{
    label: string;
    value: string;
    mono?: boolean;
}> = ({ label, value, mono }) => (
    <View style={previewStyles.row}>
        <Text style={previewStyles.label}>{label}</Text>
        <Text
            style={[previewStyles.value, mono && previewStyles.mono]}
            numberOfLines={2}
        >
            {value}
        </Text>
    </View>
);

const styles = StyleSheet.create({
    container: {
        flex: 1,
        backgroundColor: '#202225',
    },
    content: {
        padding: 20,
        paddingBottom: 40,
    },
    header: {
        alignItems: 'center',
        marginBottom: 24,
        marginTop: 8,
    },
    title: {
        color: '#ffffff',
        fontSize: 28,
        fontWeight: '800',
        letterSpacing: 1,
    },
    subtitle: {
        color: '#b9bbbe',
        fontSize: 14,
        marginTop: 4,
    },
    previewCard: {
        backgroundColor: '#2f3136',
        borderRadius: 16,
        padding: 18,
        marginBottom: 16,
        borderWidth: 1,
        borderColor: '#40444b',
    },
    previewTitle: {
        color: '#ffffff',
        fontSize: 16,
        fontWeight: '700',
        marginBottom: 14,
    },
    buttonsPreview: {
        marginTop: 6,
    },
    previewLabel: {
        color: '#b9bbbe',
        fontSize: 11,
        fontWeight: '600',
        textTransform: 'uppercase',
        letterSpacing: 0.5,
        marginBottom: 6,
    },
    buttonItem: {
        flexDirection: 'row',
        marginBottom: 6,
        backgroundColor: '#40444b',
        borderRadius: 8,
        padding: 8,
    },
    buttonIndex: {
        color: '#5865f2',
        fontSize: 13,
        fontWeight: '700',
        marginRight: 8,
        marginTop: 1,
    },
    buttonInfo: {
        flex: 1,
    },
    buttonLabel: {
        color: '#ffffff',
        fontSize: 13,
        fontWeight: '500',
    },
    buttonUrl: {
        color: '#72767d',
        fontSize: 11,
        marginTop: 2,
    },
    infoBox: {
        backgroundColor: '#2f3136',
        borderRadius: 16,
        padding: 18,
        borderWidth: 1,
        borderColor: '#5865f2',
        borderLeftWidth: 0,
    },
    infoTitle: {
        color: '#ffffff',
        fontSize: 15,
        fontWeight: '700',
        marginBottom: 10,
    },
    infoText: {
        color: '#b9bbbe',
        fontSize: 13,
        lineHeight: 20,
    },
});

const previewStyles = StyleSheet.create({
    row: {
        flexDirection: 'row',
        justifyContent: 'space-between',
        alignItems: 'flex-start',
        paddingVertical: 7,
        borderBottomWidth: StyleSheet.hairlineWidth,
        borderBottomColor: '#40444b',
    },
    label: {
        color: '#b9bbbe',
        fontSize: 12,
        fontWeight: '600',
        textTransform: 'uppercase',
        letterSpacing: 0.4,
        width: 90,
    },
    value: {
        color: '#ffffff',
        fontSize: 13,
        flex: 1,
        textAlign: 'right',
    },
    mono: {
        fontFamily: 'monospace',
        fontSize: 12,
        color: '#5865f2',
    },
});
