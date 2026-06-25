import React from 'react';
import {
    View,
    Text,
    TextInput,
    StyleSheet,
    TouchableOpacity,
} from 'react-native';
import { ButtonConfig } from '../types/config';
import { MAX_BUTTONS } from '../config/defaults';

interface Props {
    buttons: ButtonConfig[];
    onChange: (buttons: ButtonConfig[]) => void;
    readonly?: boolean;
}

/**
 * Discord aktivite butonlarını düzenlemek için bileşen.
 * En fazla 2 buton eklenebilir (Discord limiti).
 * Her butonun label ve url alanı özelleştirilebilir.
 */
export const ButtonEditor: React.FC<Props> = ({
    buttons,
    onChange,
    readonly = false,
}) => {
    const addButton = () => {
        if (buttons.length >= MAX_BUTTONS) return;
        const newId = String(Date.now());
        onChange([...buttons, { id: newId, label: '', url: '' }]);
    };

    const removeButton = (id: string) => {
        onChange(buttons.filter((b) => b.id !== id));
    };

    const updateButton = (id: string, field: keyof ButtonConfig, value: string) => {
        onChange(
            buttons.map((b) => (b.id === id ? { ...b, [field]: value } : b)),
        );
    };

    return (
        <View style={styles.container}>
            <Text style={styles.sectionTitle}>🔘 Butonlar</Text>
            <Text style={styles.sectionDesc}>
                Discord profilinizde gösterilecek tıklanabilir butonlar. En fazla {MAX_BUTTONS} adet.
            </Text>

            {buttons.map((button, index) => (
                <View key={button.id} style={styles.buttonCard}>
                    <View style={styles.buttonHeader}>
                        <Text style={styles.buttonIndex}>Buton {index + 1}</Text>
                        {!readonly && (
                            <TouchableOpacity
                                onPress={() => removeButton(button.id)}
                                style={styles.removeBtn}
                            >
                                <Text style={styles.removeBtnText}>🗑️ Kaldır</Text>
                            </TouchableOpacity>
                        )}
                    </View>

                    <Text style={styles.fieldLabel}>Etiket</Text>
                    <TextInput
                        style={styles.input}
                        value={button.label}
                        onChangeText={(v) => updateButton(button.id, 'label', v)}
                        placeholder="örn: 💬 discord.gg/dmnknd"
                        placeholderTextColor="#666"
                        editable={!readonly}
                        maxLength={31}
                    />
                    <Text style={styles.charCount}>{button.label.length}/31</Text>

                    <Text style={styles.fieldLabel}>URL</Text>
                    <TextInput
                        style={styles.input}
                        value={button.url}
                        onChangeText={(v) => updateButton(button.id, 'url', v)}
                        placeholder="https://..."
                        placeholderTextColor="#666"
                        keyboardType="url"
                        autoCapitalize="none"
                        editable={!readonly}
                    />
                </View>
            ))}

            {!readonly && buttons.length < MAX_BUTTONS && (
                <TouchableOpacity style={styles.addButton} onPress={addButton}>
                    <Text style={styles.addButtonText}>+ Buton Ekle</Text>
                </TouchableOpacity>
            )}

            {buttons.length === 0 && (
                <Text style={styles.emptyText}>
                    Henüz buton eklenmedi. Discord profilinizde buton gösterilmeyecek.
                </Text>
            )}
        </View>
    );
};

const styles = StyleSheet.create({
    container: {
        marginTop: 8,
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
    buttonCard: {
        backgroundColor: '#2f3136',
        borderRadius: 12,
        padding: 14,
        marginBottom: 12,
        borderWidth: 1,
        borderColor: '#40444b',
    },
    buttonHeader: {
        flexDirection: 'row',
        justifyContent: 'space-between',
        alignItems: 'center',
        marginBottom: 10,
    },
    buttonIndex: {
        color: '#ffffff',
        fontSize: 14,
        fontWeight: '700',
    },
    removeBtn: {
        paddingHorizontal: 8,
        paddingVertical: 4,
    },
    removeBtnText: {
        color: '#ed4245',
        fontSize: 13,
    },
    fieldLabel: {
        color: '#b9bbbe',
        fontSize: 12,
        fontWeight: '600',
        marginBottom: 4,
        textTransform: 'uppercase',
        letterSpacing: 0.5,
    },
    input: {
        backgroundColor: '#40444b',
        borderRadius: 10,
        paddingHorizontal: 14,
        paddingVertical: 10,
        color: '#ffffff',
        fontSize: 14,
        borderWidth: 1,
        borderColor: '#202225',
        marginBottom: 6,
    },
    charCount: {
        color: '#72767d',
        fontSize: 11,
        textAlign: 'right',
        marginBottom: 8,
    },
    addButton: {
        borderWidth: 2,
        borderColor: '#5865f2',
        borderStyle: 'dashed',
        borderRadius: 12,
        paddingVertical: 14,
        alignItems: 'center',
        marginTop: 4,
    },
    addButtonText: {
        color: '#5865f2',
        fontSize: 15,
        fontWeight: '700',
    },
    emptyText: {
        color: '#72767d',
        fontSize: 13,
        textAlign: 'center',
        fontStyle: 'italic',
        marginTop: 8,
    },
});
