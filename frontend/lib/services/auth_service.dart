import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/models/auth_response.dart';
import 'package:frontend/providers/api_provider.dart';
import 'package:frontend/services/token_service.dart';

final authServiceProvider = Provider((ref) {
  final dio = ref.watch(dioProvider);
  final tokenService = ref.read(tokenServiceProvider);
  return AuthService(dio, tokenService);
});

class AuthService {
  final Dio _dio;
  final TokenService _tokenService;

  AuthService(this._dio, this._tokenService);

  Future<void> requestCode(String phoneNumber) async {
    try {
      await _dio.post(
        "/auth/request-code",
        data: {'phone_number': phoneNumber},
      );
    } on DioException catch (e) {
      final statusCode = e.response?.statusCode;
      switch (statusCode) {
        case 422:
          throw ErrorDescription("Please enter a valid phone number");
        default:
          throw ErrorDescription("Request failed: $e");
      }
    }
  }

  Future<AuthResponse> verifyCode(String phoneNumber, String code) async {
    try {
      final response = await _dio.post(
        "/auth/verify-code",
        data: {'phone_number': phoneNumber, 'code': code},
      );

      final authResponse = AuthResponse.fromJson(response.data);

      await _tokenService.saveTokens(
        authResponse.token,
        authResponse.refreshToken,
      );
      return authResponse;
    } on DioException catch (e) {
      final statusCode = e.response?.statusCode;
      switch (statusCode) {
        case 422:
          throw ErrorDescription("Invalid phone number");
        case 401:
          throw ErrorDescription("Invalid or expired code");
        default:
          throw ErrorDescription("Request failed");
      }
    }
  }
}
