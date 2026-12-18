import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:flutter_tts/flutter_tts.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const VizhiPhase1App());
}

enum VizhiMode { blind, deaf, publicMode }

class LocalModeConfig {
  final bool firstLaunch;
  final VizhiMode? selectedMode;
  final String preferredLanguage;
  final bool offlineMode;
  final bool autoStartMode;

  const LocalModeConfig({
    this.firstLaunch = true,
    this.selectedMode,
    this.preferredLanguage = 'english',
    this.offlineMode = true,
    this.autoStartMode = true,
  });

  Map<String, dynamic> toJson() => {
        'first_launch': firstLaunch,
        'selected_mode': selectedMode == null
            ? null
            : selectedMode == VizhiMode.publicMode
                ? 'public'
                : selectedMode!.name,
        'preferred_language': preferredLanguage,
        'offline_mode': offlineMode,
        'auto_start_mode': autoStartMode,
      };

  static LocalModeConfig fromJson(Map<String, dynamic> map) {
    VizhiMode? mode;
    switch (map['selected_mode']) {
      case 'blind':
        mode = VizhiMode.blind;
        break;
      case 'deaf':
        mode = VizhiMode.deaf;
        break;
      case 'public':
        mode = VizhiMode.publicMode;
        break;
    }
    return LocalModeConfig(
      firstLaunch: map['first_launch'] as bool? ?? true,
      selectedMode: mode,
      preferredLanguage: map['preferred_language'] as String? ?? 'english',
      offlineMode: map['offline_mode'] as bool? ?? true,
      autoStartMode: map['auto_start_mode'] as bool? ?? true,
    );
  }
}

class VizhiPhase1App extends StatelessWidget {
  const VizhiPhase1App({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'VIZHI',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        brightness: Brightness.dark,
        scaffoldBackgroundColor: Colors.black,
        colorScheme: const ColorScheme.dark(
          primary: Color(0xFFFFD600),
          onPrimary: Colors.black,
          surface: Color(0xFF121212),
          onSurface: Colors.white,
        ),
        elevatedButtonTheme: ElevatedButtonThemeData(
          style: ElevatedButton.styleFrom(
            minimumSize: const Size(double.infinity, 72),
            backgroundColor: const Color(0xFFFFD600),
            foregroundColor: Colors.black,
            textStyle: const TextStyle(fontSize: 20, fontWeight: FontWeight.w800),
          ),
        ),
      ),
      home: const ModeRouterScreen(),
    );
  }
}

class ModeRouterScreen extends StatefulWidget {
  const ModeRouterScreen({super.key});

  @override
  State<ModeRouterScreen> createState() => _ModeRouterScreenState();
}

class _ModeRouterScreenState extends State<ModeRouterScreen> {
  static const _prefsKey = 'vizhi_local_config_v1';
  LocalModeConfig? _config;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final prefs = await SharedPreferences.getInstance();
    final raw = prefs.getString(_prefsKey);
    setState(() {
      _config = raw != null
          ? LocalModeConfig.fromJson(jsonDecode(raw) as Map<String, dynamic>)
          : const LocalModeConfig();
    });
  }

  Future<void> _saveMode(VizhiMode mode) async {
    final updated = LocalModeConfig(
      firstLaunch: false,
      selectedMode: mode,
      preferredLanguage: _config?.preferredLanguage ?? 'english',
      offlineMode: true,
      autoStartMode: true,
    );
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(_prefsKey, jsonEncode(updated.toJson()));
    setState(() => _config = updated);
  }

  Future<void> _resetToOnboarding() async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.remove(_prefsKey);
    setState(() => _config = const LocalModeConfig());
  }

  @override
  Widget build(BuildContext context) {
    final cfg = _config;
    if (cfg == null) {
      return const Scaffold(body: Center(child: CircularProgressIndicator()));
    }
    if (cfg.firstLaunch || cfg.selectedMode == null || !cfg.autoStartMode) {
      return OnboardingModeScreen(onSelectMode: _saveMode);
    }
    return ModeHomeScreen(
      mode: cfg.selectedMode!,
      onChangeMode: _resetToOnboarding,
    );
  }
}

class OnboardingModeScreen extends StatefulWidget {
  final ValueChanged<VizhiMode> onSelectMode;

  const OnboardingModeScreen({super.key, required this.onSelectMode});

  @override
  State<OnboardingModeScreen> createState() => _OnboardingModeScreenState();
}

class _OnboardingModeScreenState extends State<OnboardingModeScreen> {
  final FlutterTts _tts = FlutterTts();

  @override
  void initState() {
    super.initState();
    _speakOnboardingPrompt();
  }

  Future<void> _speakOnboardingPrompt() async {
    try {
      await _tts.setLanguage('en-IN');
      await _tts.speak(
        'Welcome to VIZHI. How would you like to use this application? '
        'Option 1: Visually Impaired, Blind Mode. '
        'Option 2: Hearing Impaired, Deaf Mode. '
        'Option 3: Public, General Communication. '
        'Note: VIZHI is an aid and never replaces a white cane or guide dog.',
      );
    } catch (_) {}
  }

  @override
  void dispose() {
    _tts.stop();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('VIZHI — Setup')),
      body: ListView(
        padding: const EdgeInsets.all(20),
        children: [
          Semantics(
            header: true,
            child: const Text(
              'How would you like to use this application?',
              style: TextStyle(fontSize: 24, fontWeight: FontWeight.bold),
            ),
          ),
          const SizedBox(height: 12),
          const Text(
            'Safety notice: Obstacle detection is an aid and never replaces a white cane or guide dog. Camera and microphone start only with your permission and a visible indicator.',
            style: TextStyle(fontSize: 16, color: Colors.white70),
          ),
          const SizedBox(height: 24),
          Semantics(
            button: true,
            label: 'Visually Impaired, Blind Mode',
            child: ElevatedButton.icon(
              icon: const Icon(Icons.visibility, size: 28),
              label: const Text('1. Visually Impaired — Blind Mode'),
              onPressed: () => widget.onSelectMode(VizhiMode.blind),
            ),
          ),
          const SizedBox(height: 16),
          Semantics(
            button: true,
            label: 'Hearing Impaired, Deaf Mode',
            child: ElevatedButton.icon(
              icon: const Icon(Icons.hearing, size: 28),
              label: const Text('2. Hearing Impaired — Deaf Mode'),
              onPressed: () => widget.onSelectMode(VizhiMode.deaf),
            ),
          ),
          const SizedBox(height: 16),
          Semantics(
            button: true,
            label: 'Public, General Communication Mode',
            child: ElevatedButton.icon(
              icon: const Icon(Icons.people, size: 28),
              label: const Text('3. Public — General Communication'),
              onPressed: () => widget.onSelectMode(VizhiMode.publicMode),
            ),
          ),
        ],
      ),
    );
  }
}

class ModeHomeScreen extends StatelessWidget {
  final VizhiMode mode;
  final VoidCallback onChangeMode;

  const ModeHomeScreen({
    super.key,
    required this.mode,
    required this.onChangeMode,
  });

  String get _title => switch (mode) {
        VizhiMode.blind => 'VIZHI — Blind Mode',
        VizhiMode.deaf => 'VIZHI — Deaf Mode',
        VizhiMode.publicMode => 'VIZHI — Public Mode',
      };

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: Text(_title),
        actions: [
          IconButton(
            icon: const Icon(Icons.settings),
            tooltip: 'Change Mode in Settings',
            onPressed: onChangeMode,
          ),
        ],
      ),
      body: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Semantics(
              liveRegion: true,
              child: Container(
                padding: const EdgeInsets.all(16),
                decoration: BoxDecoration(
                  color: const Color(0xFF121212),
                  border: Border.all(color: const Color(0xFFFFD600), width: 2),
                  borderRadius: BorderRadius.circular(12),
                ),
                child: Text(
                  '$_title active (Offline-First). Camera and microphone are OFF until you start a feature.',
                  style: const TextStyle(fontSize: 18),
                ),
              ),
            ),
            const Spacer(),
            ElevatedButton.icon(
              icon: const Icon(Icons.swap_horiz),
              label: const Text('Switch Mode (Settings)'),
              onPressed: onChangeMode,
            ),
          ],
        ),
      ),
    );
  }
}
