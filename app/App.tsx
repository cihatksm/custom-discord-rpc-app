import React from 'react';
import { StatusBar, Text } from 'react-native';
import { NavigationContainer } from '@react-navigation/native';
import { createBottomTabNavigator } from '@react-navigation/bottom-tabs';
import { HomeScreen } from './src/screens/HomeScreen';
import { SettingsScreen } from './src/screens/SettingsScreen';

const Tab = createBottomTabNavigator();

/** Emoji tabanlı basit ikon bileşeni (native modül gerektirmez) */
const TabIcon: React.FC<{ emoji: string; color: string; size: number }> = ({
    emoji,
    size,
}) => <Text style={{ fontSize: size }}>{emoji}</Text>;

/**
 * DMNKND Discord RPC — React Native Windows Uygulaması
 *
 * Discord Rich Presence'ı kolayca yönetmek için masaüstü uygulaması.
 * Tüm ayarlar (clientId, aktivite detayları, butonlar) kişiselleştirilebilir.
 *
 * Gereksinim: Discord masaüstü uygulaması açık ve
 * Ayarlar > Oyun Etkinliği > "Oyun etkinliğini göster" etkin olmalı.
 */
const App: React.FC = () => {
    return (
        <NavigationContainer
            theme={{
                dark: true,
                colors: {
                    primary: '#5865f2',
                    background: '#202225',
                    card: '#2f3136',
                    text: '#ffffff',
                    border: '#40444b',
                    notification: '#ed4245',
                },
            }}
        >
            <StatusBar barStyle="light-content" backgroundColor="#202225" />
            <Tab.Navigator
                screenOptions={{
                    headerStyle: {
                        backgroundColor: '#2f3136',
                        shadowColor: 'transparent',
                        elevation: 0,
                    },
                    headerTintColor: '#ffffff',
                    headerTitleStyle: { fontWeight: '700' },
                    tabBarStyle: {
                        backgroundColor: '#2f3136',
                        borderTopColor: '#40444b',
                        borderTopWidth: 1,
                        height: 60,
                        paddingBottom: 8,
                        paddingTop: 6,
                    },
                    tabBarActiveTintColor: '#5865f2',
                    tabBarInactiveTintColor: '#72767d',
                    tabBarLabelStyle: { fontSize: 12, fontWeight: '600' },
                }}
            >
                <Tab.Screen
                    name="Home"
                    component={HomeScreen}
                    options={{
                        title: 'Ana Sayfa',
                        headerTitle: '🏠 DMNKND RPC',
                        tabBarLabel: 'Ana Sayfa',
                        tabBarIcon: (props) => <TabIcon {...props} emoji="🏠" />,
                    }}
                />
                <Tab.Screen
                    name="Settings"
                    component={SettingsScreen}
                    options={{
                        title: 'Ayarlar',
                        headerTitle: '⚙️ Ayarlar',
                        tabBarLabel: 'Ayarlar',
                        tabBarIcon: (props) => <TabIcon {...props} emoji="⚙️" />,
                    }}
                />
            </Tab.Navigator>
        </NavigationContainer>
    );
};

export default App;
