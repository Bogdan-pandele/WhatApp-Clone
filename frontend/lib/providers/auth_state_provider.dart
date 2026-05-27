import 'package:flutter_riverpod/legacy.dart';
import 'package:frontend/services/token_service.dart';

enum AuthStatus { authenticated, unauthenticated }

class AuthNotifier extends StateNotifier<AuthStatus> {
  final TokenService _tokenService;

  AuthNotifier(this._tokenService) : super(AuthStatus.unauthenticated) {
    _checkAuth();
  }

  Future<void> _checkAuth() async {
    final token = await _tokenService.getToken();
    if (token != null) {
      state = AuthStatus.authenticated;
    } else {
      state = AuthStatus.unauthenticated;
    }
  }

  void login() {
    state = AuthStatus.authenticated;
  }

  Future<void> logout() async {
    await _tokenService.deleteTokens();
    state = AuthStatus.unauthenticated;
  }
}

final authStateProvider = StateNotifierProvider<AuthNotifier, AuthStatus>((
  ref,
) {
  return AuthNotifier(ref.read(tokenServiceProvider));
});
