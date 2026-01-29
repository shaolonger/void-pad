import 'package:flutter/foundation.dart';

/// Application state model
class AppState extends ChangeNotifier {
  SessionState _sessionState = SessionState.noVault;
  String? _vaultPath;
  int _entryCount = 0;
  String? _error;
  bool _isLoading = false;

  SessionState get sessionState => _sessionState;
  String? get vaultPath => _vaultPath;
  int get entryCount => _entryCount;
  String? get error => _error;
  bool get isLoading => _isLoading;

  bool get isUnlocked => _sessionState == SessionState.unlocked;
  bool get isLocked => _sessionState == SessionState.locked;
  bool get hasVault => _sessionState != SessionState.noVault;

  void setLoading(bool loading) {
    _isLoading = loading;
    notifyListeners();
  }

  void setError(String? error) {
    _error = error;
    notifyListeners();
  }

  void clearError() {
    _error = null;
    notifyListeners();
  }

  void updateSession({
    required SessionState state,
    String? vaultPath,
    int? entryCount,
  }) {
    _sessionState = state;
    _vaultPath = vaultPath;
    _entryCount = entryCount ?? 0;
    _error = null;
    notifyListeners();
  }

  void reset() {
    _sessionState = SessionState.noVault;
    _vaultPath = null;
    _entryCount = 0;
    _error = null;
    _isLoading = false;
    notifyListeners();
  }
}

/// Session states
enum SessionState { noVault, locked, unlocked }
