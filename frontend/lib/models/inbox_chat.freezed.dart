// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'inbox_chat.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$InboxChat implements DiagnosticableTreeMixin {

@JsonKey(name: "chat_id") String get chatId;@JsonKey(name: "is_group") bool get isGroup;@JsonKey(name: "group_name") String? get groupName;@JsonKey(name: "other_user_name") String? get otherUserName;@JsonKey(name: "other_user_picture") String? get otherUserPicture;@JsonKey(name: "last_sender_name") String? get lastSenderName;@JsonKey(name: "last_sender_id") String? get lastSenderId;@JsonKey(name: "last_message") String get lastMessage;@JsonKey(name: "last_message_at") DateTime? get lastMessageAt;@JsonKey(name: "unread_count") int get unreadCount;
/// Create a copy of InboxChat
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$InboxChatCopyWith<InboxChat> get copyWith => _$InboxChatCopyWithImpl<InboxChat>(this as InboxChat, _$identity);

  /// Serializes this InboxChat to a JSON map.
  Map<String, dynamic> toJson();

@override
void debugFillProperties(DiagnosticPropertiesBuilder properties) {
  properties
    ..add(DiagnosticsProperty('type', 'InboxChat'))
    ..add(DiagnosticsProperty('chatId', chatId))..add(DiagnosticsProperty('isGroup', isGroup))..add(DiagnosticsProperty('groupName', groupName))..add(DiagnosticsProperty('otherUserName', otherUserName))..add(DiagnosticsProperty('otherUserPicture', otherUserPicture))..add(DiagnosticsProperty('lastSenderName', lastSenderName))..add(DiagnosticsProperty('lastSenderId', lastSenderId))..add(DiagnosticsProperty('lastMessage', lastMessage))..add(DiagnosticsProperty('lastMessageAt', lastMessageAt))..add(DiagnosticsProperty('unreadCount', unreadCount));
}

@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is InboxChat&&(identical(other.chatId, chatId) || other.chatId == chatId)&&(identical(other.isGroup, isGroup) || other.isGroup == isGroup)&&(identical(other.groupName, groupName) || other.groupName == groupName)&&(identical(other.otherUserName, otherUserName) || other.otherUserName == otherUserName)&&(identical(other.otherUserPicture, otherUserPicture) || other.otherUserPicture == otherUserPicture)&&(identical(other.lastSenderName, lastSenderName) || other.lastSenderName == lastSenderName)&&(identical(other.lastSenderId, lastSenderId) || other.lastSenderId == lastSenderId)&&(identical(other.lastMessage, lastMessage) || other.lastMessage == lastMessage)&&(identical(other.lastMessageAt, lastMessageAt) || other.lastMessageAt == lastMessageAt)&&(identical(other.unreadCount, unreadCount) || other.unreadCount == unreadCount));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode => Object.hash(runtimeType,chatId,isGroup,groupName,otherUserName,otherUserPicture,lastSenderName,lastSenderId,lastMessage,lastMessageAt,unreadCount);

@override
String toString({ DiagnosticLevel minLevel = DiagnosticLevel.info }) {
  return 'InboxChat(chatId: $chatId, isGroup: $isGroup, groupName: $groupName, otherUserName: $otherUserName, otherUserPicture: $otherUserPicture, lastSenderName: $lastSenderName, lastSenderId: $lastSenderId, lastMessage: $lastMessage, lastMessageAt: $lastMessageAt, unreadCount: $unreadCount)';
}


}

/// @nodoc
abstract mixin class $InboxChatCopyWith<$Res>  {
  factory $InboxChatCopyWith(InboxChat value, $Res Function(InboxChat) _then) = _$InboxChatCopyWithImpl;
@useResult
$Res call({
@JsonKey(name: "chat_id") String chatId,@JsonKey(name: "is_group") bool isGroup,@JsonKey(name: "group_name") String? groupName,@JsonKey(name: "other_user_name") String? otherUserName,@JsonKey(name: "other_user_picture") String? otherUserPicture,@JsonKey(name: "last_sender_name") String? lastSenderName,@JsonKey(name: "last_sender_id") String? lastSenderId,@JsonKey(name: "last_message") String lastMessage,@JsonKey(name: "last_message_at") DateTime? lastMessageAt,@JsonKey(name: "unread_count") int unreadCount
});




}
/// @nodoc
class _$InboxChatCopyWithImpl<$Res>
    implements $InboxChatCopyWith<$Res> {
  _$InboxChatCopyWithImpl(this._self, this._then);

  final InboxChat _self;
  final $Res Function(InboxChat) _then;

/// Create a copy of InboxChat
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? chatId = null,Object? isGroup = null,Object? groupName = freezed,Object? otherUserName = freezed,Object? otherUserPicture = freezed,Object? lastSenderName = freezed,Object? lastSenderId = freezed,Object? lastMessage = null,Object? lastMessageAt = freezed,Object? unreadCount = null,}) {
  return _then(_self.copyWith(
chatId: null == chatId ? _self.chatId : chatId // ignore: cast_nullable_to_non_nullable
as String,isGroup: null == isGroup ? _self.isGroup : isGroup // ignore: cast_nullable_to_non_nullable
as bool,groupName: freezed == groupName ? _self.groupName : groupName // ignore: cast_nullable_to_non_nullable
as String?,otherUserName: freezed == otherUserName ? _self.otherUserName : otherUserName // ignore: cast_nullable_to_non_nullable
as String?,otherUserPicture: freezed == otherUserPicture ? _self.otherUserPicture : otherUserPicture // ignore: cast_nullable_to_non_nullable
as String?,lastSenderName: freezed == lastSenderName ? _self.lastSenderName : lastSenderName // ignore: cast_nullable_to_non_nullable
as String?,lastSenderId: freezed == lastSenderId ? _self.lastSenderId : lastSenderId // ignore: cast_nullable_to_non_nullable
as String?,lastMessage: null == lastMessage ? _self.lastMessage : lastMessage // ignore: cast_nullable_to_non_nullable
as String,lastMessageAt: freezed == lastMessageAt ? _self.lastMessageAt : lastMessageAt // ignore: cast_nullable_to_non_nullable
as DateTime?,unreadCount: null == unreadCount ? _self.unreadCount : unreadCount // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [InboxChat].
extension InboxChatPatterns on InboxChat {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _InboxChat value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _InboxChat() when $default != null:
return $default(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _InboxChat value)  $default,){
final _that = this;
switch (_that) {
case _InboxChat():
return $default(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _InboxChat value)?  $default,){
final _that = this;
switch (_that) {
case _InboxChat() when $default != null:
return $default(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(name: "chat_id")  String chatId, @JsonKey(name: "is_group")  bool isGroup, @JsonKey(name: "group_name")  String? groupName, @JsonKey(name: "other_user_name")  String? otherUserName, @JsonKey(name: "other_user_picture")  String? otherUserPicture, @JsonKey(name: "last_sender_name")  String? lastSenderName, @JsonKey(name: "last_sender_id")  String? lastSenderId, @JsonKey(name: "last_message")  String lastMessage, @JsonKey(name: "last_message_at")  DateTime? lastMessageAt, @JsonKey(name: "unread_count")  int unreadCount)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _InboxChat() when $default != null:
return $default(_that.chatId,_that.isGroup,_that.groupName,_that.otherUserName,_that.otherUserPicture,_that.lastSenderName,_that.lastSenderId,_that.lastMessage,_that.lastMessageAt,_that.unreadCount);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(name: "chat_id")  String chatId, @JsonKey(name: "is_group")  bool isGroup, @JsonKey(name: "group_name")  String? groupName, @JsonKey(name: "other_user_name")  String? otherUserName, @JsonKey(name: "other_user_picture")  String? otherUserPicture, @JsonKey(name: "last_sender_name")  String? lastSenderName, @JsonKey(name: "last_sender_id")  String? lastSenderId, @JsonKey(name: "last_message")  String lastMessage, @JsonKey(name: "last_message_at")  DateTime? lastMessageAt, @JsonKey(name: "unread_count")  int unreadCount)  $default,) {final _that = this;
switch (_that) {
case _InboxChat():
return $default(_that.chatId,_that.isGroup,_that.groupName,_that.otherUserName,_that.otherUserPicture,_that.lastSenderName,_that.lastSenderId,_that.lastMessage,_that.lastMessageAt,_that.unreadCount);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(name: "chat_id")  String chatId, @JsonKey(name: "is_group")  bool isGroup, @JsonKey(name: "group_name")  String? groupName, @JsonKey(name: "other_user_name")  String? otherUserName, @JsonKey(name: "other_user_picture")  String? otherUserPicture, @JsonKey(name: "last_sender_name")  String? lastSenderName, @JsonKey(name: "last_sender_id")  String? lastSenderId, @JsonKey(name: "last_message")  String lastMessage, @JsonKey(name: "last_message_at")  DateTime? lastMessageAt, @JsonKey(name: "unread_count")  int unreadCount)?  $default,) {final _that = this;
switch (_that) {
case _InboxChat() when $default != null:
return $default(_that.chatId,_that.isGroup,_that.groupName,_that.otherUserName,_that.otherUserPicture,_that.lastSenderName,_that.lastSenderId,_that.lastMessage,_that.lastMessageAt,_that.unreadCount);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _InboxChat with DiagnosticableTreeMixin implements InboxChat {
  const _InboxChat({@JsonKey(name: "chat_id") required this.chatId, @JsonKey(name: "is_group") required this.isGroup, @JsonKey(name: "group_name") this.groupName, @JsonKey(name: "other_user_name") this.otherUserName, @JsonKey(name: "other_user_picture") this.otherUserPicture, @JsonKey(name: "last_sender_name") this.lastSenderName, @JsonKey(name: "last_sender_id") this.lastSenderId, @JsonKey(name: "last_message") required this.lastMessage, @JsonKey(name: "last_message_at") this.lastMessageAt, @JsonKey(name: "unread_count") required this.unreadCount});
  factory _InboxChat.fromJson(Map<String, dynamic> json) => _$InboxChatFromJson(json);

@override@JsonKey(name: "chat_id") final  String chatId;
@override@JsonKey(name: "is_group") final  bool isGroup;
@override@JsonKey(name: "group_name") final  String? groupName;
@override@JsonKey(name: "other_user_name") final  String? otherUserName;
@override@JsonKey(name: "other_user_picture") final  String? otherUserPicture;
@override@JsonKey(name: "last_sender_name") final  String? lastSenderName;
@override@JsonKey(name: "last_sender_id") final  String? lastSenderId;
@override@JsonKey(name: "last_message") final  String lastMessage;
@override@JsonKey(name: "last_message_at") final  DateTime? lastMessageAt;
@override@JsonKey(name: "unread_count") final  int unreadCount;

/// Create a copy of InboxChat
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$InboxChatCopyWith<_InboxChat> get copyWith => __$InboxChatCopyWithImpl<_InboxChat>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$InboxChatToJson(this, );
}
@override
void debugFillProperties(DiagnosticPropertiesBuilder properties) {
  properties
    ..add(DiagnosticsProperty('type', 'InboxChat'))
    ..add(DiagnosticsProperty('chatId', chatId))..add(DiagnosticsProperty('isGroup', isGroup))..add(DiagnosticsProperty('groupName', groupName))..add(DiagnosticsProperty('otherUserName', otherUserName))..add(DiagnosticsProperty('otherUserPicture', otherUserPicture))..add(DiagnosticsProperty('lastSenderName', lastSenderName))..add(DiagnosticsProperty('lastSenderId', lastSenderId))..add(DiagnosticsProperty('lastMessage', lastMessage))..add(DiagnosticsProperty('lastMessageAt', lastMessageAt))..add(DiagnosticsProperty('unreadCount', unreadCount));
}

@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _InboxChat&&(identical(other.chatId, chatId) || other.chatId == chatId)&&(identical(other.isGroup, isGroup) || other.isGroup == isGroup)&&(identical(other.groupName, groupName) || other.groupName == groupName)&&(identical(other.otherUserName, otherUserName) || other.otherUserName == otherUserName)&&(identical(other.otherUserPicture, otherUserPicture) || other.otherUserPicture == otherUserPicture)&&(identical(other.lastSenderName, lastSenderName) || other.lastSenderName == lastSenderName)&&(identical(other.lastSenderId, lastSenderId) || other.lastSenderId == lastSenderId)&&(identical(other.lastMessage, lastMessage) || other.lastMessage == lastMessage)&&(identical(other.lastMessageAt, lastMessageAt) || other.lastMessageAt == lastMessageAt)&&(identical(other.unreadCount, unreadCount) || other.unreadCount == unreadCount));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode => Object.hash(runtimeType,chatId,isGroup,groupName,otherUserName,otherUserPicture,lastSenderName,lastSenderId,lastMessage,lastMessageAt,unreadCount);

@override
String toString({ DiagnosticLevel minLevel = DiagnosticLevel.info }) {
  return 'InboxChat(chatId: $chatId, isGroup: $isGroup, groupName: $groupName, otherUserName: $otherUserName, otherUserPicture: $otherUserPicture, lastSenderName: $lastSenderName, lastSenderId: $lastSenderId, lastMessage: $lastMessage, lastMessageAt: $lastMessageAt, unreadCount: $unreadCount)';
}


}

/// @nodoc
abstract mixin class _$InboxChatCopyWith<$Res> implements $InboxChatCopyWith<$Res> {
  factory _$InboxChatCopyWith(_InboxChat value, $Res Function(_InboxChat) _then) = __$InboxChatCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(name: "chat_id") String chatId,@JsonKey(name: "is_group") bool isGroup,@JsonKey(name: "group_name") String? groupName,@JsonKey(name: "other_user_name") String? otherUserName,@JsonKey(name: "other_user_picture") String? otherUserPicture,@JsonKey(name: "last_sender_name") String? lastSenderName,@JsonKey(name: "last_sender_id") String? lastSenderId,@JsonKey(name: "last_message") String lastMessage,@JsonKey(name: "last_message_at") DateTime? lastMessageAt,@JsonKey(name: "unread_count") int unreadCount
});




}
/// @nodoc
class __$InboxChatCopyWithImpl<$Res>
    implements _$InboxChatCopyWith<$Res> {
  __$InboxChatCopyWithImpl(this._self, this._then);

  final _InboxChat _self;
  final $Res Function(_InboxChat) _then;

/// Create a copy of InboxChat
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? chatId = null,Object? isGroup = null,Object? groupName = freezed,Object? otherUserName = freezed,Object? otherUserPicture = freezed,Object? lastSenderName = freezed,Object? lastSenderId = freezed,Object? lastMessage = null,Object? lastMessageAt = freezed,Object? unreadCount = null,}) {
  return _then(_InboxChat(
chatId: null == chatId ? _self.chatId : chatId // ignore: cast_nullable_to_non_nullable
as String,isGroup: null == isGroup ? _self.isGroup : isGroup // ignore: cast_nullable_to_non_nullable
as bool,groupName: freezed == groupName ? _self.groupName : groupName // ignore: cast_nullable_to_non_nullable
as String?,otherUserName: freezed == otherUserName ? _self.otherUserName : otherUserName // ignore: cast_nullable_to_non_nullable
as String?,otherUserPicture: freezed == otherUserPicture ? _self.otherUserPicture : otherUserPicture // ignore: cast_nullable_to_non_nullable
as String?,lastSenderName: freezed == lastSenderName ? _self.lastSenderName : lastSenderName // ignore: cast_nullable_to_non_nullable
as String?,lastSenderId: freezed == lastSenderId ? _self.lastSenderId : lastSenderId // ignore: cast_nullable_to_non_nullable
as String?,lastMessage: null == lastMessage ? _self.lastMessage : lastMessage // ignore: cast_nullable_to_non_nullable
as String,lastMessageAt: freezed == lastMessageAt ? _self.lastMessageAt : lastMessageAt // ignore: cast_nullable_to_non_nullable
as DateTime?,unreadCount: null == unreadCount ? _self.unreadCount : unreadCount // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

// dart format on
