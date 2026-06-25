import AsyncStorage from '@react-native-async-storage/async-storage';
import { AppConfig } from '../types/config';
import { DEFAULT_CONFIG } from '../config/defaults';

const STORAGE_KEY = '@dmnknd_rpc_config';

/**
 * AsyncStorage tabanlı yapılandırma saklama servisi.
 * Kullanıcının özelleştirdiği tüm ayarları kalıcı olarak saklar.
 */
export class ConfigStorage {
    /** Kaydedilmiş ayarları yükle, yoksa varsayılanları döndür */
    static async load(): Promise<AppConfig> {
        try {
            const json = await AsyncStorage.getItem(STORAGE_KEY);
            if (json) {
                const parsed = JSON.parse(json);
                return deepMerge(DEFAULT_CONFIG, parsed);
            }
        } catch (e) {
            console.error('Ayarlar yüklenirken hata:', e);
        }
        return JSON.parse(JSON.stringify(DEFAULT_CONFIG));
    }

    /** Mevcut ayarları AsyncStorage'a kaydet */
    static async save(config: AppConfig): Promise<void> {
        try {
            await AsyncStorage.setItem(STORAGE_KEY, JSON.stringify(config));
        } catch (e) {
            console.error('Ayarlar kaydedilirken hata:', e);
            throw e;
        }
    }

    /** Tüm ayarları sıfırlayıp varsayılanlara döndür */
    static async reset(): Promise<AppConfig> {
        try {
            await AsyncStorage.removeItem(STORAGE_KEY);
        } catch (e) {
            console.error('Ayarlar sıfırlanırken hata:', e);
        }
        return JSON.parse(JSON.stringify(DEFAULT_CONFIG));
    }
}

/** İç içe nesneleri birleştir (activity.buttons gibi derin alanlar için) */
function deepMerge(
    defaults: Record<string, any>,
    overrides: Record<string, any>,
): Record<string, any> {
    const result = { ...defaults };
    for (const key of Object.keys(overrides)) {
        if (
            overrides[key] &&
            typeof overrides[key] === 'object' &&
            !Array.isArray(overrides[key]) &&
            defaults[key] &&
            typeof defaults[key] === 'object'
        ) {
            result[key] = deepMerge(defaults[key], overrides[key]);
        } else {
            result[key] = overrides[key];
        }
    }
    return result;
}
