import React from 'react';
import {
    View,
    Text,
    TextInput,
    StyleSheet,
    ScrollView,
    Switch,
} from 'react-native';
import { ActivityConfig } from '../types/config';

interface Props {
    config: ActivityConfig;
    onChange: (config: ActivityConfig) => void;
    readonly?: boolean;
}

/**
 * Aktivite ayarlarını düzenlemek için form bileşeni.
 * name, largeImageKey, details, url, state, stateUrl, startDate
 * gibi tüm özelleştirilebilir alanları içerir.
 */
export const ActivityForm: React.FC<Props> = ({
    config,
    onChange,
    readonly = false,
}) => {
    const update = (key: keyof ActivityConfig, value: any) => {
        onChange({ ...config, [key]: value });
    };

    return (
        <ScrollView style={styles.container} showsVerticalScrollIndicator={false}>
            <Text style={styles.sectionTitle}>🎮 Aktivite Detayları</Text>
            <Text style={styles.sectionDesc}>
                Discord profilinizde gösterilecek oyun etkinliği bilgileri.
            </Text>

            <Field label="Oyun Adı" required>
                <TextInput
                    style={styles.input}
                    value={config.name}
                    onChangeText={(v) => update('name', v)}
                    placeholder="örn: Dominion Kingdom"
                    placeholderTextColor="#666"
                    editable={!readonly}
                />
            </Field>

            <Field label="Büyük Resim Key" required>
                <TextInput
                    style={styles.input}
                    value={config.largeImageKey}
                    onChangeText={(v) => update('largeImageKey', v)}
                    placeholder="örn: dominion_kingdom"
                    placeholderTextColor="#666"
                    editable={!readonly}
                />
                <Text style={styles.hint}>
                    Discord Developer Portal → Rich Presence → Art Assets altında yüklediğiniz resmin adı.
                </Text>
            </Field>

            <Field label="Ana Açıklama (Details)" required>
                <TextInput
                    style={[styles.input, styles.multiline]}
                    value={config.details}
                    onChangeText={(v) => update('details', v)}
                    placeholder="Büyük resmin altındaki ilk satır"
                    placeholderTextColor="#666"
                    multiline
                    numberOfLines={2}
                    editable={!readonly}
                />
            </Field>

            <Field label="URL (Detay linki)">
                <TextInput
                    style={styles.input}
                    value={config.url}
                    onChangeText={(v) => update('url', v)}
                    placeholder="https://..."
                    placeholderTextColor="#666"
                    keyboardType="url"
                    autoCapitalize="none"
                    editable={!readonly}
                />
            </Field>

            <Field label="Durum (State)" required>
                <TextInput
                    style={styles.input}
                    value={config.state}
                    onChangeText={(v) => update('state', v)}
                    placeholder="İkinci açıklama satırı"
                    placeholderTextColor="#666"
                    editable={!readonly}
                />
            </Field>

            <Field label="Durum URL (State linki)">
                <TextInput
                    style={styles.input}
                    value={config.stateUrl}
                    onChangeText={(v) => update('stateUrl', v)}
                    placeholder="https://..."
                    placeholderTextColor="#666"
                    keyboardType="url"
                    autoCapitalize="none"
                    editable={!readonly}
                />
            </Field>

            <Field label="Başlangıç Tarihi" required>
                <TextInput
                    style={styles.input}
                    value={config.startDate}
                    onChangeText={(v) => update('startDate', v)}
                    placeholder="YYYY-MM-DD"
                    placeholderTextColor="#666"
                    editable={!readonly}
                />
                <Text style={styles.hint}>
                    "X zamandır oynuyor" sayacının başlangıcı. Format: YIL-AY-GÜN
                </Text>
            </Field>
        </ScrollView>
    );
};

/** Etiketli input sarmalayıcı */
const Field: React.FC<{
    label: string;
    required?: boolean;
    children: React.ReactNode;
}> = ({ label, required, children }) => (
    <View style={fieldStyles.wrapper}>
        <Text style={fieldStyles.label}>
            {label}
            {required && <Text style={fieldStyles.required}> *</Text>}
        </Text>
        {children}
    </View>
);

const styles = StyleSheet.create({
    container: {
        flex: 1,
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
        marginBottom: 16,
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
    multiline: {
        minHeight: 60,
        textAlignVertical: 'top',
    },
    hint: {
        color: '#72767d',
        fontSize: 11,
        marginTop: 4,
        lineHeight: 15,
    },
});

const fieldStyles = StyleSheet.create({
    wrapper: {
        marginBottom: 16,
    },
    label: {
        color: '#b9bbbe',
        fontSize: 13,
        fontWeight: '600',
        marginBottom: 6,
        textTransform: 'uppercase',
        letterSpacing: 0.5,
    },
    required: {
        color: '#ed4245',
    },
});
