import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/providers/chat_provider.dart';
import 'package:frontend/screens/web/home/chat_list.dart';
import 'package:frontend/shared/top_bar.dart';
import 'package:frontend/widgets/chat_window.dart';

class HomePage extends ConsumerStatefulWidget {
  const HomePage({super.key});

  @override
  ConsumerState<ConsumerStatefulWidget> createState() => _HomeState();
}

class _HomeState extends ConsumerState<HomePage> {
  @override
  Widget build(BuildContext context) {
    final selectedChatId = ref.watch(chatProvider);

    final isWideScreen = MediaQuery.of(context).size.width > 600;

    return TopBar(
      child: isWideScreen
          ? Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Flexible(flex: 2, fit: FlexFit.tight, child: ChatList()),
                Flexible(
                  flex: 5,
                  fit: FlexFit.tight,
                  child: selectedChatId != null
                      ? ChatWindow()
                      : const Center(
                          child: Text("Select a chat to start a conversation"),
                        ),
                ),
              ],
            )
          : (selectedChatId != null ? ChatWindow() : ChatList()),
    );
  }
}
