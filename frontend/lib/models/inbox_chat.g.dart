// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'inbox_chat.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_InboxChat _$InboxChatFromJson(Map<String, dynamic> json) => _InboxChat(
  chatId: json['chat_id'] as String,
  isGroup: json['is_group'] as bool,
  groupName: json['group_name'] as String?,
  otherUserName: json['other_user_name'] as String?,
  otherUserPicture: json['other_user_picture'] as String?,
  lastSenderName: json['last_sender_name'] as String?,
  lastSenderId: json['last_sender_id'] as String?,
  lastMessage: json['last_message'] as String,
  lastMessageAt: json['last_message_at'] == null
      ? null
      : DateTime.parse(json['last_message_at'] as String),
  unreadCount: (json['unread_count'] as num).toInt(),
);

Map<String, dynamic> _$InboxChatToJson(_InboxChat instance) =>
    <String, dynamic>{
      'chat_id': instance.chatId,
      'is_group': instance.isGroup,
      'group_name': instance.groupName,
      'other_user_name': instance.otherUserName,
      'other_user_picture': instance.otherUserPicture,
      'last_sender_name': instance.lastSenderName,
      'last_sender_id': instance.lastSenderId,
      'last_message': instance.lastMessage,
      'last_message_at': instance.lastMessageAt?.toIso8601String(),
      'unread_count': instance.unreadCount,
    };
