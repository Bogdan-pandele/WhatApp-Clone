import 'package:freezed_annotation/freezed_annotation.dart';

part 'message.freezed.dart';
part 'message.g.dart';

@freezed
sealed class Message with _$Message {
  const factory Message({
    required String id,
    @JsonKey(name: "chat_id") required String chatId,
    @JsonKey(name: "sender_id") required String senderId,
    @JsonKey(name: "created_at") required DateTime createdAt,
    required String content,
    @JsonKey(name: "media_url") String? mediaUrl,
    @JsonKey(name: "message_type") required String messageType,
  }) = _Message;

  factory Message.fromJson(Map<String, dynamic> json) =>
      _$MessageFromJson(json);
}
