import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/models/inbox_chat.dart';
import 'package:frontend/providers/chat_provider.dart';

class ChatListItem extends ConsumerWidget {
  final InboxChat chat;

  const ChatListItem({super.key, required this.chat});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final name = chat.isGroup ? chat.groupName : chat.otherUserName;

    return ListTile(
      leading: CircleAvatar(
        backgroundColor: Colors.green,
        backgroundImage: chat.otherUserPicture != null
            ? NetworkImage(chat.otherUserPicture!)
            : null,
        child: chat.otherUserPicture == null
            ? Icon(Icons.person, color: Colors.grey[600])
            : null,
      ),
      title: Text(name ?? "Unknown"),
      subtitle: Text(
        chat.lastSenderName != null
            ? '${chat.lastSenderName}: ${chat.lastMessage}'
            : chat.lastMessage,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
      ),
      onTap: () => ref.read(chatProvider.notifier).state = chat.chatId,
    );
  }
}
