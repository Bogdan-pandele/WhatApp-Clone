import 'package:flutter/foundation.dart';
import 'package:freezed_annotation/freezed_annotation.dart';

part 'inbox_chat.freezed.dart';
part 'inbox_chat.g.dart';

@freezed
sealed class InboxChat with _$InboxChat {
  const factory InboxChat({
    @JsonKey(name: "chat_id") required String chatId,
    @JsonKey(name: "is_group") required bool isGroup,
    @JsonKey(name: "group_name") String? groupName,
    @JsonKey(name: "other_user_name") String? otherUserName,
    @JsonKey(name: "other_user_picture") String? otherUserPicture,
    @JsonKey(name: "last_sender_name") String? lastSenderName,
    @JsonKey(name: "last_sender_id") String? lastSenderId,
    @JsonKey(name: "last_message") required String lastMessage,
    @JsonKey(name: "last_message_at") DateTime? lastMessageAt,
    @JsonKey(name: "unread_count") required int unreadCount,
  }) = _InboxChat;

  factory InboxChat.fromJson(Map<String, dynamic> json) =>
      _$InboxChatFromJson(json);
}
