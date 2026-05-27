import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/models/message.dart';
import 'package:frontend/providers/auth_provider.dart';
import 'package:frontend/providers/chat_provider.dart';
import 'package:frontend/services/message_service.dart';

class ChatWindow extends ConsumerStatefulWidget {
  const ChatWindow({super.key});

  @override
  ConsumerState<ConsumerStatefulWidget> createState() => _ChatWindowState();
}

class _ChatWindowState extends ConsumerState<ChatWindow> {
  final TextEditingController _messageController = TextEditingController();

  @override
  void dispose() {
    _messageController.dispose();
    super.dispose();
  }

  Future<void> sendMessage(String chatId) async {
    final text = _messageController.text.trim();
    if (text.isEmpty) return;
    final myUserId = ref.read(myUserIdProvider).value;
    try {
      await ref
          .read(messageServiceProvider)
          .send(chatId, myUserId!, text, "Text");

      _messageController.clear();

      ref.invalidate(messagesProvider);
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(
          context,
        ).showSnackBar(SnackBar(content: Text("Failed to send message")));
      }
    }
  }

  Future<List<Message>> fetchMessages(String chatId, WidgetRef ref) {
    return ref.read(messageServiceProvider).fetchForChat(chatId);
  }

  @override
  Widget build(BuildContext context) {
    final chatId = ref.watch(chatProvider);
    final messages = ref.watch(messagesProvider);
    final myUserId = ref.watch(myUserIdProvider).value;
    return Column(
      children: [
        Expanded(
          child: messages.when(
            loading: () => const Center(
              child: CircularProgressIndicator(color: Colors.green),
            ),
            error: (error, stack) => Center(child: Text('Eroare: $error')),
            data: (messages) {
              if (messages.isEmpty) {
                return const Center(child: Text("No messages sent"));
              }

              return ListView.builder(
                reverse: true,
                itemCount: messages.length,
                itemBuilder: (context, index) {
                  final message = messages[index];
                  final isMe = message.senderId == myUserId;

                  return MessageBox(message: message, isMe: isMe);
                },
              );
            },
          ),
        ),

        Padding(
          padding: const EdgeInsets.all(12.0),
          child: Row(
            children: [
              Expanded(
                child: TextField(
                  controller: _messageController,
                  decoration: InputDecoration(
                    hintText: "No messages sent",
                    filled: true,
                    fillColor: Colors.grey[22],
                    contentPadding: const EdgeInsets.symmetric(
                      horizontal: 16,
                      vertical: 10,
                    ),
                    border: OutlineInputBorder(
                      borderRadius: BorderRadius.circular(24),
                      borderSide: BorderSide.none,
                    ),
                  ),
                  onSubmitted: (_) => sendMessage(chatId!),
                ),
              ),
              const SizedBox(width: 8),
              CircleAvatar(
                backgroundColor: Colors.green,
                child: IconButton(
                  icon: const Icon(Icons.send, color: Colors.white),
                  onPressed: () => sendMessage(chatId!),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class MessageBox extends StatelessWidget {
  final Message message;
  final bool isMe;

  const MessageBox({super.key, required this.message, required this.isMe});

  @override
  Widget build(BuildContext context) {
    return Align(
      alignment: isMe ? Alignment.centerRight : Alignment.centerLeft,
      child: Container(
        margin: const EdgeInsets.symmetric(vertical: 4, horizontal: 16),
        padding: const EdgeInsets.symmetric(vertical: 10, horizontal: 16),
        decoration: BoxDecoration(borderRadius: BorderRadius.circular(16)),
        child: Text(message.content),
      ),
    );
  }
}
