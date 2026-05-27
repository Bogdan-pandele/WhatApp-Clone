import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/models/inbox_chat.dart';
import 'package:frontend/providers/api_provider.dart';

final chatServiceProvider = Provider((ref) {
  final dio = ref.watch(dioProvider);
  return ChatInboxService(dio);
});

class ChatInboxService {
  final Dio _dio;

  ChatInboxService(this._dio);

  Future<List<InboxChat>> fetchInbox() async {
    try {
      final response = await _dio.get("/chats/inbox");
      final List<dynamic> data = response.data;
      return data
          .map((json) => InboxChat.fromJson(json as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      final statusCode = e.response?.statusCode;

      switch (statusCode) {
        case 401:
          throw ErrorDescription("Unauthorized");
        default:
          throw ErrorDescription("Request failed");
      }
    }
  }

  Future<String> startNewChat(String targetUserUuid) async {
    try {
      final response = await _dio.post(
        "/chats",
        data: {
          "is_group": false,
          "participants": [targetUserUuid],
        },
      );
      return response.data['id'];
    } on DioException catch (e) {
      throw ErrorDescription("Failed to create chat: ${e.message}");
    }
  }
}

final chatInboxServiceProvider = FutureProvider<List<InboxChat>>((ref) async {
  final result = ref.watch(chatServiceProvider);
  return await result.fetchInbox();
});
