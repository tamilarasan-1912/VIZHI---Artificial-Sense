import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'package:ffi/ffi.dart';

typedef _OneStrNative = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _OneStrDart = Pointer<Utf8> Function(Pointer<Utf8>);

typedef _TwoStrNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _TwoStrDart = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);

typedef _CurrencyNative = Pointer<Utf8> Function(Uint32, Float, Bool);
typedef _CurrencyDart = Pointer<Utf8> Function(int, double, bool);

typedef _FreeNative = Void Function(Pointer<Utf8>);
typedef _FreeDart = void Function(Pointer<Utf8>);

class VizhiFfi {
  DynamicLibrary? _lib;
  _OneStrDart? _textToBraille;
  _OneStrDart? _brailleToText;
  _TwoStrDart? _sanitizeSafety;
  _CurrencyDart? _evaluateCurrency;
  _FreeDart? _freeString;

  bool get isAvailable => _lib != null;

  VizhiFfi() {
    try {
      if (Platform.isAndroid) {
        final lib = DynamicLibrary.open('libvizhi_core.so');
        _textToBraille = lib.lookupFunction<_OneStrNative, _OneStrDart>('vizhi_text_to_braille_json');
        _brailleToText = lib.lookupFunction<_OneStrNative, _OneStrDart>('vizhi_braille_to_text_json');
        _sanitizeSafety = lib.lookupFunction<_TwoStrNative, _TwoStrDart>('vizhi_sanitize_safety_json');
        _evaluateCurrency = lib.lookupFunction<_CurrencyNative, _CurrencyDart>('vizhi_evaluate_currency_json');
        _freeString = lib.lookupFunction<_FreeNative, _FreeDart>('vizhi_free_string');
        _lib = lib;
      }
    } catch (_) {
      _lib = null;
    }
  }

  String _consume(Pointer<Utf8> ptr) {
    try {
      return ptr.toDartString();
    } finally {
      _freeString?.call(ptr);
    }
  }

  Map<String, dynamic>? textToBraille(String input) {
    final fn = _textToBraille;
    if (fn == null) return null;
    final ptr = input.toNativeUtf8();
    try {
      return jsonDecode(_consume(fn(ptr))) as Map<String, dynamic>;
    } finally {
      malloc.free(ptr);
    }
  }

  Map<String, dynamic>? brailleToText(String input) {
    final fn = _brailleToText;
    if (fn == null) return null;
    final ptr = input.toNativeUtf8();
    try {
      return jsonDecode(_consume(fn(ptr))) as Map<String, dynamic>;
    } finally {
      malloc.free(ptr);
    }
  }

  Map<String, dynamic>? sanitizeSafety(String input, {String language = 'english'}) {
    final fn = _sanitizeSafety;
    if (fn == null) return null;
    final inPtr = input.toNativeUtf8();
    final langPtr = language.toNativeUtf8();
    try {
      return jsonDecode(_consume(fn(inPtr, langPtr))) as Map<String, dynamic>;
    } finally {
      malloc.free(inPtr);
      malloc.free(langPtr);
    }
  }

  Map<String, dynamic>? evaluateCurrency(int denomination, double confidence, bool qualityOk) {
    final fn = _evaluateCurrency;
    if (fn == null) return null;
    return jsonDecode(_consume(fn(denomination, confidence, qualityOk))) as Map<String, dynamic>;
  }
}
