import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/services/token_service.dart';

final myUserIdProvider = FutureProvider<String?>((ref) async {
  return await ref.read(tokenServiceProvider).getMyUserId();
});
