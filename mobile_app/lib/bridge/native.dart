import 'dart:ffi' as ffi;
import 'package:ffi/ffi.dart';
import 'dart:io';
import 'dart:convert';

/// VoidPad native FFI bindings
class VoidPadNative {
  static VoidPadNative? _instance;
  late final ffi.DynamicLibrary _dylib;

  // Function type definitions
  late final ffi.Pointer<Utf8> Function(ffi.Pointer<Utf8>, ffi.Pointer<Utf8>)
  _createVault;
  late final ffi.Pointer<Utf8> Function(ffi.Pointer<Utf8>, ffi.Pointer<Utf8>)
  _openVault;
  late final ffi.Pointer<Utf8> Function() _lockVault;
  late final ffi.Pointer<Utf8> Function() _getSessionState;
  late final ffi.Pointer<Utf8> Function() _listEntries;
  late final ffi.Pointer<Utf8> Function(ffi.Pointer<Utf8>, ffi.Pointer<Utf8>)
  _createEntry;
  late final void Function(ffi.Pointer<Utf8>) _freeString;

  VoidPadNative._() {
    // Load the native library
    if (Platform.isAndroid) {
      _dylib = ffi.DynamicLibrary.open('libvoidpad_mobile_bridge.so');
    } else if (Platform.isIOS) {
      _dylib = ffi.DynamicLibrary.process();
    } else {
      throw UnsupportedError('Unsupported platform');
    }

    // Bind functions
    _createVault = _dylib
        .lookup<
          ffi.NativeFunction<
            ffi.Pointer<Utf8> Function(ffi.Pointer<Utf8>, ffi.Pointer<Utf8>)
          >
        >('voidpad_create_vault')
        .asFunction();

    _openVault = _dylib
        .lookup<
          ffi.NativeFunction<
            ffi.Pointer<Utf8> Function(ffi.Pointer<Utf8>, ffi.Pointer<Utf8>)
          >
        >('voidpad_open_vault')
        .asFunction();

    _lockVault = _dylib
        .lookup<ffi.NativeFunction<ffi.Pointer<Utf8> Function()>>(
          'voidpad_lock_vault',
        )
        .asFunction();

    _getSessionState = _dylib
        .lookup<ffi.NativeFunction<ffi.Pointer<Utf8> Function()>>(
          'voidpad_get_session_state',
        )
        .asFunction();

    _listEntries = _dylib
        .lookup<ffi.NativeFunction<ffi.Pointer<Utf8> Function()>>(
          'voidpad_list_entries',
        )
        .asFunction();

    _createEntry = _dylib
        .lookup<
          ffi.NativeFunction<
            ffi.Pointer<Utf8> Function(ffi.Pointer<Utf8>, ffi.Pointer<Utf8>)
          >
        >('voidpad_create_entry')
        .asFunction();

    _freeString = _dylib
        .lookup<ffi.NativeFunction<ffi.Void Function(ffi.Pointer<Utf8>)>>(
          'voidpad_free_string',
        )
        .asFunction();
  }

  static VoidPadNative get instance {
    _instance ??= VoidPadNative._();
    return _instance!;
  }

  /// Helper to convert Dart string to C string
  ffi.Pointer<Utf8> _toUtf8(String str) {
    final units = utf8.encode(str);
    final ptr = malloc<ffi.Uint8>(units.length + 1);
    final nativeString = ptr.asTypedList(units.length + 1);
    nativeString.setAll(0, units);
    nativeString[units.length] = 0;
    return ptr.cast<Utf8>();
  }

  /// Helper to convert C string to Dart string
  String _fromUtf8(ffi.Pointer<Utf8> ptr) {
    final length = _strlen(ptr);
    final units = ptr.cast<ffi.Uint8>().asTypedList(length);
    return utf8.decode(units);
  }

  /// Calculate string length
  int _strlen(ffi.Pointer<Utf8> ptr) {
    var len = 0;
    while (ptr.cast<ffi.Uint8>()[len] != 0) {
      len++;
    }
    return len;
  }

  /// Parse JSON response from FFI
  ApiResponse _parseResponse(ffi.Pointer<Utf8> jsonPtr) {
    final jsonStr = _fromUtf8(jsonPtr);
    _freeString(jsonPtr);

    final json = jsonDecode(jsonStr) as Map<String, dynamic>;
    return ApiResponse(
      success: json['success'] as bool,
      data: json['data'],
      error: json['error'] as String?,
    );
  }

  /// Create a new vault
  ApiResponse createVault(String vaultPath, String password) {
    final pathPtr = _toUtf8(vaultPath);
    final passPtr = _toUtf8(password);

    try {
      final resultPtr = _createVault(pathPtr, passPtr);
      return _parseResponse(resultPtr);
    } finally {
      malloc.free(pathPtr);
      malloc.free(passPtr);
    }
  }

  /// Open an existing vault
  ApiResponse openVault(String vaultPath, String password) {
    final pathPtr = _toUtf8(vaultPath);
    final passPtr = _toUtf8(password);

    try {
      final resultPtr = _openVault(pathPtr, passPtr);
      return _parseResponse(resultPtr);
    } finally {
      malloc.free(pathPtr);
      malloc.free(passPtr);
    }
  }

  /// Lock the vault
  ApiResponse lockVault() {
    final resultPtr = _lockVault();
    return _parseResponse(resultPtr);
  }

  /// Get session state
  ApiResponse<SessionStateData> getSessionState() {
    final resultPtr = _getSessionState();
    final response = _parseResponse(resultPtr);

    if (response.success && response.data != null) {
      return ApiResponse<SessionStateData>(
        success: true,
        data: SessionStateData.fromJson(response.data as Map<String, dynamic>),
        error: null,
      );
    }

    return ApiResponse<SessionStateData>(
      success: false,
      data: null,
      error: response.error,
    );
  }

  /// List all entries
  ApiResponse<List<EntryData>> listEntries() {
    final resultPtr = _listEntries();
    final response = _parseResponse(resultPtr);

    if (response.success && response.data != null) {
      final entries = (response.data as List)
          .map((e) => EntryData.fromJson(e as Map<String, dynamic>))
          .toList();

      return ApiResponse<List<EntryData>>(
        success: true,
        data: entries,
        error: null,
      );
    }

    return ApiResponse<List<EntryData>>(
      success: false,
      data: null,
      error: response.error,
    );
  }

  /// Create a new entry
  ApiResponse<String> createEntry(String title, String content) {
    final titlePtr = _toUtf8(title);
    final contentPtr = _toUtf8(content);

    try {
      final resultPtr = _createEntry(titlePtr, contentPtr);
      final response = _parseResponse(resultPtr);

      if (response.success && response.data != null) {
        return ApiResponse<String>(
          success: true,
          data: response.data as String,
          error: null,
        );
      }

      return ApiResponse<String>(
        success: false,
        data: null,
        error: response.error,
      );
    } finally {
      malloc.free(titlePtr);
      malloc.free(contentPtr);
    }
  }
}

/// Generic API response wrapper
class ApiResponse<T> {
  final bool success;
  final T? data;
  final String? error;

  ApiResponse({required this.success, required this.data, required this.error});
}

/// Session state data
class SessionStateData {
  final bool isUnlocked;
  final String? vaultPath;
  final int entryCount;

  SessionStateData({
    required this.isUnlocked,
    required this.vaultPath,
    required this.entryCount,
  });

  factory SessionStateData.fromJson(Map<String, dynamic> json) {
    return SessionStateData(
      isUnlocked: json['is_unlocked'] as bool,
      vaultPath: json['vault_path'] as String?,
      entryCount: json['entry_count'] as int,
    );
  }
}

/// Entry data
class EntryData {
  final String id;
  final String title;
  final String content;
  final DateTime createdAt;
  final DateTime updatedAt;

  EntryData({
    required this.id,
    required this.title,
    required this.content,
    required this.createdAt,
    required this.updatedAt,
  });

  factory EntryData.fromJson(Map<String, dynamic> json) {
    return EntryData(
      id: json['id'] as String,
      title: json['title'] as String,
      content: json['content'] as String,
      createdAt: DateTime.fromMillisecondsSinceEpoch(
        (json['created_at'] as int) * 1000,
      ),
      updatedAt: DateTime.fromMillisecondsSinceEpoch(
        (json['updated_at'] as int) * 1000,
      ),
    );
  }
}

/// FFI type alias
typedef Utf8 = ffi.Uint8;
