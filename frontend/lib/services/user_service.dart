import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/providers/api_provider.dart';

final userServiceProvider = Provider((ref) {
  final dio = ref.watch(dioProvider);
  return UserService(dio);
});

class UserService {
  final Dio _dio;
  const UserService(this._dio);

  Future<String?> findUserByPhone(String phoneNumber) async {
    try {
      final response = await _dio.get("/users/phone/$phoneNumber");
      return response.data['id'];
    } on DioException catch (e) {
      if (e.response?.statusCode == 404) {
        throw ErrorDescription("User not found");
      } else {
        throw ErrorDescription("Something went wrong.");
      }
    }
  }
}
