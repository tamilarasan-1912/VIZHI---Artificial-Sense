import 'package:camera/camera.dart';
import 'package:flutter/material.dart';
import 'package:flutter_tts/flutter_tts.dart';
import 'package:google_mlkit_text_recognition/google_mlkit_text_recognition.dart';
import 'vizhi_ffi.dart';

class CameraOcrScreen extends StatefulWidget {
  final VizhiFfi ffi;

  const CameraOcrScreen({super.key, required this.ffi});

  @override
  State<CameraOcrScreen> createState() => _CameraOcrScreenState();
}

class _CameraOcrScreenState extends State<CameraOcrScreen> {
  CameraController? _controller;
  final TextRecognizer _recognizer = TextRecognizer(script: TextRecognitionScript.latin);
  final FlutterTts _tts = FlutterTts();

  bool _initializing = true;
  bool _scanning = false;
  String? _error;
  String _ocrResult = '';
  bool _safetyFlagged = false;

  @override
  void initState() {
    super.initState();
    _startCamera();
  }

  Future<void> _startCamera() async {
    try {
      final cameras = await availableCameras();
      if (cameras.isEmpty) {
        setState(() {
          _error = 'No camera available on this device.';
          _initializing = false;
        });
        return;
      }
      final back = cameras.firstWhere(
        (c) => c.lensDirection == CameraLensDirection.back,
        orElse: () => cameras.first,
      );
      final ctrl = CameraController(
        back,
        ResolutionPreset.medium,
        enableAudio: false, // Privacy rule: camera-only, never request mic
      );
      await ctrl.initialize();
      if (!mounted) {
        await ctrl.dispose();
        return;
      }
      setState(() {
        _controller = ctrl;
        _initializing = false;
      });
      await _speak('Camera is on. Point at text and tap Read Text Now.');
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = 'Camera permission denied or unavailable: $e';
        _initializing = false;
      });
    }
  }

  Future<void> _speak(String text) async {
    try {
      await _tts.setLanguage('en-IN');
      await _tts.stop();
      await _tts.speak(text);
    } catch (_) {}
  }

  Future<void> _captureAndRead() async {
    final ctrl = _controller;
    if (ctrl == null || !ctrl.value.isInitialized || _scanning) return;

    setState(() => _scanning = true);
    try {
      final file = await ctrl.takePicture();
      final inputImage = InputImage.fromFilePath(file.path);
      final recognized = await _recognizer.processImage(inputImage);
      final raw = recognized.text.trim();

      if (raw.isEmpty) {
        const msg = 'No clear text detected. Hold steady and try again.';
        setState(() {
          _ocrResult = msg;
          _safetyFlagged = false;
        });
        await _speak(msg);
      } else {
        // Route every OCR result through Rust Safety Engine before speaking
        final guarded = widget.ffi.sanitizeSafety(raw, language: 'english');
        final safeText = (guarded?['text'] as String?) ?? raw;
        final flagged = (guarded?['flagged'] as bool?) ?? false;
        setState(() {
          _ocrResult = safeText;
          _safetyFlagged = flagged;
        });
        await _speak(safeText);
      }
    } catch (e) {
      setState(() => _ocrResult = 'OCR failed: $e');
    } finally {
      if (mounted) setState(() => _scanning = false);
    }
  }

  Future<void> _stopAndClose() async {
    await _tts.stop();
    await _controller?.dispose();
    _controller = null;
    if (mounted) Navigator.of(context).pop();
  }

  @override
  void dispose() {
    _tts.stop();
    _recognizer.close();
    _controller?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final ctrl = _controller;
    return Scaffold(
      appBar: AppBar(title: const Text('VIZHI — Offline OCR (A3)')),
      body: SafeArea(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            // Mandatory visible CAMERA ON privacy indicator
            Semantics(
              liveRegion: true,
              child: Container(
                padding: const EdgeInsets.symmetric(vertical: 10, horizontal: 16),
                color: ctrl != null && ctrl.value.isInitialized
                    ? Colors.red.shade900
                    : Colors.grey.shade900,
                child: Row(
                  children: [
                    const Icon(Icons.videocam, color: Colors.white),
                    const SizedBox(width: 10),
                    Text(
                      ctrl != null && ctrl.value.isInitialized
                          ? 'CAMERA ON • OFFLINE • MIC OFF'
                          : 'CAMERA STARTING...',
                      style: const TextStyle(
                        fontSize: 15,
                        fontWeight: FontWeight.w800,
                        color: Colors.white,
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(
              child: _initializing
                  ? const Center(child: CircularProgressIndicator())
                  : _error != null
                      ? Padding(
                          padding: const EdgeInsets.all(20),
                          child: Center(
                            child: Text(_error!, style: const TextStyle(fontSize: 18)),
                          ),
                        )
                      : CameraPreview(ctrl!),
            ),
            if (_ocrResult.isNotEmpty)
              Container(
                constraints: const BoxConstraints(maxHeight: 150),
                padding: const EdgeInsets.all(14),
                color: _safetyFlagged ? Colors.amber.shade900 : const Color(0xFF161616),
                child: SingleChildScrollView(
                  child: Text(
                    _safetyFlagged ? '[SAFETY GUARDRAIL]\n$_ocrResult' : _ocrResult,
                    style: const TextStyle(fontSize: 16, color: Colors.white),
                  ),
                ),
              ),
            Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  ElevatedButton.icon(
                    icon: Icon(_scanning ? Icons.hourglass_top : Icons.document_scanner),
                    label: Text(_scanning ? 'Reading Text...' : 'Read Text Now (Offline OCR)'),
                    onPressed: (_initializing || _error != null || _scanning)
                        ? null
                        : _captureAndRead,
                  ),
                  const SizedBox(height: 10),
                  OutlinedButton.icon(
                    style: OutlinedButton.styleFrom(
                      minimumSize: const Size(double.infinity, 56),
                      side: const BorderSide(color: Colors.redAccent, width: 2),
                      foregroundColor: Colors.redAccent,
                    ),
                    icon: const Icon(Icons.videocam_off),
                    label: const Text(
                      'STOP CAMERA',
                      style: TextStyle(fontSize: 18, fontWeight: FontWeight.w800),
                    ),
                    onPressed: _stopAndClose,
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
