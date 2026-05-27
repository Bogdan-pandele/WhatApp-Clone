import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/services/chat_inbox_service.dart';
import 'package:frontend/services/user_service.dart';
import 'package:frontend/widgets/chat_list_item.dart';

class ChatList extends ConsumerStatefulWidget {
  const ChatList({super.key});

  @override
  ConsumerState<ChatList> createState() => _ChatListState();
}

class _ChatListState extends ConsumerState<ChatList> {
  bool _isAddingChat = false;

  final _phoneController = TextEditingController();

  @override
  void dispose() {
    _phoneController.dispose();
    super.dispose();
  }

  Future<void> _submitNewChat() async {
    final phone = _phoneController.text;
    if (phone.isEmpty) return;

    try {
      final userService = ref.read(userServiceProvider);
      final chatService = ref.read(chatServiceProvider);

      final targetUuid = await userService.findUserByPhone(phone);

      if (targetUuid == null) {
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            const SnackBar(
              content: Text("Warning: No user found with that number!"),
              backgroundColor: Colors.red,
            ),
          );
        }
        return;
      }

      await chatService.startNewChat(targetUuid);

      ref.invalidate(chatInboxServiceProvider);

      setState(() {
        _isAddingChat = false;
        _phoneController.clear();
      });
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(
          context,
        ).showSnackBar(SnackBar(content: Text("Failed: $e")));
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final inbox = ref.watch(chatInboxServiceProvider);

    return Container(
      color: Theme.of(context).colorScheme.surfaceContainerHigh,
      child: Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(12),
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                const Text(
                  'Chats',
                  style: TextStyle(fontSize: 20, fontWeight: FontWeight.bold),
                ),
                IconButton(
                  icon: Icon(_isAddingChat ? Icons.close : Icons.add_comment),
                  onPressed: () {
                    setState(() {
                      _isAddingChat = !_isAddingChat;
                      if (!_isAddingChat) _phoneController.clear();
                    });
                  },
                ),
              ],
            ),
          ),

          if (_isAddingChat)
            Padding(
              padding: const EdgeInsets.only(left: 12, right: 12, bottom: 12),
              child: Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _phoneController,
                      keyboardType: TextInputType.phone,
                      decoration: const InputDecoration(
                        hintText: "Enter phone...",
                        isDense: true,
                        border: OutlineInputBorder(),
                      ),
                      onSubmitted: (_) => _submitNewChat(),
                    ),
                  ),
                  const SizedBox(width: 8),
                  IconButton.filled(
                    icon: const Icon(Icons.add),
                    onPressed: _submitNewChat,
                  ),
                ],
              ),
            ),

          const Divider(height: 1),

          Expanded(
            child: inbox.when(
              data: (chats) {
                if (chats.isEmpty) {
                  return const Center(child: Text("No conversations yet"));
                } else {
                  return ListView.builder(
                    itemCount: chats.length,
                    itemBuilder: (context, index) {
                      final chat = chats[index];
                      return ChatListItem(chat: chat);
                    },
                  );
                }
              },
              error: (e, _) => const Center(child: Text("An error occurred")),
              loading: () => const Center(child: CircularProgressIndicator()),
            ),
          ),
        ],
      ),
    );
  }
}
