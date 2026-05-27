import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/interceptors/auth_interceptor.dart';
import 'package:frontend/providers/auth_state_provider.dart';
import 'package:frontend/services/token_service.dart';

final dioProvider = Provider<Dio>((ref) {
  final dio = Dio(
    BaseOptions(
      baseUrl: "http://127.0.0.1:8080",
      connectTimeout: Duration(seconds: 5),
      receiveTimeout: Duration(seconds: 5),
      headers: {
        'Content-Type': 'application/json',
        'Accept': 'application/json',
      },
    ),
  );
  final tokenService = ref.read(tokenServiceProvider);
  dio.interceptors.add(
    AuthInterceptor(
      tokenService,
      onLogout: () {
        ref.read(authStateProvider.notifier).logout();
      },
    ),
  );

  return dio;
});
