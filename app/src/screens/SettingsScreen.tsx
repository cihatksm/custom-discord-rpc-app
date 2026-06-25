import React, { useEffect, useState, useCallback } from 'react';
import {
    View,
    Text,
    TextInput,
    StyleSheet,
    ScrollView,
    TouchableOpacity,
    Alert,
    KeyboardAvoidingView,
    Platform,
} from 'react-native';
import { ActivityForm } from '../components/ActivityForm';
import { ButtonEditor } from '../components/ButtonEditor';
import { ConfigStorage } from '../services/ConfigStorage';
import { AppConfig, ActivityConfig } from '../types/config';
import { DEFAULT_CONFIG } from '../config/defaults';

/**
 * Ayarlar ekranı — Tüm Discord RPC ayarlarının kişiselleştirildiği form.
 *
 * Özelleştirilebilir alanlar:
 * - clientId: Discord uygulama ID'si
 * - activity.name: Oyun adı
 * - activity.largeImageKey: Büyük resim asset key
 * - activity.details: Ana açıklama
 * - activity.url: Detay linki
 * - activity.state: Durum metni
 * - activity.stateUrl: Durum linki
 * - activity.startDate: Başlangıç tarihi
 * - activity.buttons: Buton listesi (label + url)
 */
export const SettingsScreen: React.FC = () => {
    const [config, setConfig] = useState<AppConfig>(DEFAULT_CONFIG);
    const [loaded, setLoaded] = useState(false);
    const [saving, setSaving] = useState(false);

    // Sayfa açıldığında kaydedilmiş ayarları yükle
    useEffect(() => {
        ConfigStorage.load().then((saved) => {
            setConfig(saved);
            setLoaded(true);
        });
    }, []);

    // Aktivite alt alanlarını güncelle
    const updateActivity = useCallback((activity: ActivityConfig) => {
        setConfig((prev) => ({ ...prev, activity }));
    }, []);

    // Kaydet
    const handleSave = useCallback(async () => {
        // Basit doğrulama
        if (!config.clientId.trim()) {
            Alert.alert('Eksik Bilgi', 'Client ID alanı zorunludur.');
            return;
        }
        if (!config.activity.name.trim()) {
            Alert.alert('Eksik Bilgi', 'Oyun adı alanı zorunludur.');
            return;
        }

        setSaving(true);
        try {
            await ConfigStorage.save(config);
            Alert.alert('✅ Kaydedildi', 'Ayarlarınız başarıyla kaydedildi.', [
                { text: 'Tamam' },
            ]);
        } catch (e) {
            Alert.alert('Hata', 'Ayarlar kaydedilirken bir hata oluştu.');
        } finally {
            setSaving(false);
        }
    }, [config]);

    // Sıfırla
    const handleReset = useCallback(() => {
        Alert.alert(
            'Sıfırla',
            'Tüm ayarlar varsayılan değerlere dönecek. Emin misiniz?',
            [
                { text: 'İptal', style: 'cancel' },
                {
                    text: 'Sıfırla',
                    style: 'destructive',
                    onPress: async () => {
                        const defaults = await ConfigStorage.reset();
                        setConfig(defaults);
                        Alert.alert('✅ Sıfırlandı', 'Ayarlar varsayılan değerlere döndü.');
                    },
                },
            ],
        );
    }, []);

    if (!loaded) {
        return (
            <View style={styles.loadingContainer}>
                <Text style={styles.loadingText}>Ayarlar yükleniyor...</Text>
            </View>
        );
    }

    return (
        <KeyboardAvoidingView
            style={styles.container}
            behavior={Platform.OS === 'ios' ? 'padding' : undefined}
        >
            <ScrollView
                style={styles.scrollView}
                contentContainerStyle={styles.content}
                showsVerticalScrollIndicator={false}
                keyboardShouldPersistTaps="handled"
            >
                {/* Client ID */}
                <Text style={styles.sectionTitle}>🔑 Client ID</Text>
                <Text style={styles.sectionDesc}>
                    Discord Developer Portal'dan aldığınız uygulama Client ID'si.
                    Bu olmadan RPC çalışmaz.
                </Text>
                <TextInput
                    style={styles.input}
                    value={config.clientId}
                    onChangeText={(v) => setConfig((p) => ({ ...p, clientId: v }))}
                    placeholder="örn: 1519661393048240170"
                    placeholderTextColor="#666"
                    keyboardType="numeric"
                />

                <View style={styles.divider} />

                {/* Aktivite formu */}
                <ActivityForm config={config.activity} onChange={updateActivity} />

                <View style={styles.divider} />

                {/* Buton editörü */}
                <ButtonEditor
                    buttons={config.activity.buttons}
                    onChange={(buttons) =>
                        updateActivity({ ...config.activity, buttons })
                    }
                />

                <View style={styles.divider} />

                {/* Aksiyon butonları */}
                <TouchableOpacity
                    style={styles.saveButton}
                    onPress={handleSave}
                    disabled={saving}
                    activeOpacity={0.8}
                >
                    <Text style={styles.saveButtonText}>
                        {saving ? '⏳ Kaydediliyor...' : '💾 Ayarları Kaydet'}
                    </Text>
                </TouchableOpacity>

                <TouchableOpacity
                    style={styles.resetButton}
                    onPress={handleReset}
                    activeOpacity={0.8}
                >
                    <Text style={styles.resetButtonText}>🔄 Varsayılanlara Döndür</Text>
                </TouchableOpacity>

                <View style={{ height: 40 }} />
            </ScrollView>
        </KeyboardAvoidingView>
    );
};

const styles = StyleSheet.create({
    container: {
        flex: 1,
        backgroundColor: '#202225',
    },
    scrollView: {
        flex: 1,
    },
    content: {
        padding: 20,
        paddingBottom: 40,
    },
    loadingContainer: {
        flex: 1,
        backgroundColor: '#202225',
        justifyContent: 'center',
        alignItems: 'center',
    },
    loadingText: {
        color: '#b9bbbe',
        fontSize: 16,
    },
    sectionTitle: {
        color: '#ffffff',
        fontSize: 18,
        fontWeight: '700',
        marginBottom: 4,
    },
    sectionDesc: {
        color: '#b9bbbe',
        fontSize: 13,
        marginBottom: 12,
        lineHeight: 18,
    },
    input: {
        backgroundColor: '#40444b',
        borderRadius: 10,
        paddingHorizontal: 14,
        paddingVertical: 12,
        color: '#ffffff',
        fontSize: 15,
        borderWidth: 1,
        borderColor: '#202225',
    },
    divider: {
        height: 1,
        backgroundColor: '#40444b',
        marginVertical: 24,
    },
    saveButton: {
        backgroundColor: '#5865f2',
        borderRadius: 12,
        paddingVertical: 16,
        alignItems: 'center',
        marginBottom: 12,
    },
    saveButtonText: {
        color: '#ffffff',
        fontSize: 16,
        fontWeight: '700',
    },
    resetButton: {
        borderWidth: 1,
        borderColor: '#ed4245',
        borderRadius: 12,
        paddingVertical: 14,
        alignItems: 'center',
    },
    resetButtonText: {
        color: '#ed4245',
        fontSize: 14,
        fontWeight: '600',
    },
});
