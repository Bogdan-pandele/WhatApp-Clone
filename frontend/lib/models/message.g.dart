// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'message.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_Message _$MessageFromJson(Map<String, dynamic> json) => _Message(
  id: json['id'] as String,
  chatId: json['chat_id'] as String,
  senderId: json['sender_id'] as String,
  createdAt: DateTime.parse(json['created_at'] as String),
  content: json['content'] as String,
  mediaUrl: json['media_url'] as String?,
  messageType: json['message_type'] as String,
);

Map<String, dynamic> _$MessageToJson(_Message instance) => <String, dynamic>{
  'id': instance.id,
  'chat_id': instance.chatId,
  'sender_id': instance.senderId,
  'created_at': instance.createdAt.toIso8601String(),
  'content': instance.content,
  'media_url': instance.mediaUrl,
  'message_type': instance.messageType,
};
