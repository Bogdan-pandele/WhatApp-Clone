import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:frontend/services/token_service.dart';

class AuthInterceptor extends InterceptorsWrapper {
  final TokenService _tokenService;
  final VoidCallback onLogout;

  AuthInterceptor(this._tokenService, {required this.onLogout});

  @override
  void onRequest(
    RequestOptions options,
    RequestInterceptorHandler handler,
  ) async {
    final token = await _tokenService.getToken();
    if (token != null) {
      options.headers['Authorization'] = 'Bearer $token';
    }
    return handler.next(options);
  }

  @override
  void onError(DioException err, ErrorInterceptorHandler handler) async {
    if (err.response?.statusCode == 401) {
      final refreshToken = await _tokenService.getRefreshToken();
      if (refreshToken == null) {
        onLogout();
        return handler.next(err);
      }

      try {
        final response = await Dio().post(
          'http://127.0.0.1:8080/auth/refresh',
          data: {'refresh_token': refreshToken},
        );

        final newToken = response.data['token'];
        if (newToken == null) {
          onLogout();
          return handler.next(err);
        }
        await _tokenService.saveTokens(newToken, refreshToken);

        err.requestOptions.headers['Authorization'] = 'Bearer $newToken';
        final retryResponse = await Dio().fetch(err.requestOptions);
        return handler.resolve(retryResponse);
      } catch (e) {
        onLogout();
        return handler.next(err);
      }
    }
    return handler.next(err);
  }
}
