import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/models/message.dart';
import 'package:frontend/providers/api_provider.dart';
import 'package:frontend/providers/chat_provider.dart';

final messagesProvider = FutureProvider<List<Message>>((ref) async {
  final chatId = ref.watch(chatProvider);
  if (chatId == null) return [];

  return ref.read(messageServiceProvider).fetchForChat(chatId);
});

final messageServiceProvider = Provider((ref) {
  final dio = ref.watch(dioProvider);
  return MessageService(dio);
});

class MessageService {
  final Dio _dio;

  MessageService(this._dio);

  Future<List<Message>> fetchForChat(String chatId) async {
    try {
      final response = await _dio.get("/chats/$chatId/messages");
      final List<dynamic> data = response.data;
      return data
          .map((json) => Message.fromJson(json as Map<String, dynamic>))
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

  Future<void> send(
    String chatId,
    String senderId,
    String content,
    String messageType,
  ) async {
    await _dio.post(
      "/messages",
      data: {
        "chat_id": chatId,
        "sender_id": senderId,
        "content": content,
        "message_type": messageType,
      },
    );
  }
}
