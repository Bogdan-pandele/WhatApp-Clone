import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:frontend/providers/auth_state_provider.dart';
import 'package:frontend/screens/home_decider.dart';
import 'package:frontend/screens/login_decider.dart';
import 'package:go_router/go_router.dart';

final routerProvider = Provider<GoRouter>((ref) {
  final authState = ref.watch(authStateProvider);
  return GoRouter(
    initialLocation: '/home',
    redirect: (context, state) {
      final isLoggingIn = state.matchedLocation == '/login';
      final isAuthenticated = authState == AuthStatus.authenticated;

      if (isAuthenticated && isLoggingIn) {
        return '/home';
      }

      if (!isAuthenticated && !isLoggingIn) {
        return '/login';
      }

      return null;
    },
    routes: [
      GoRoute(
        path: '/login',
        builder: (context, state) => const LoginDecider(),
      ),
      GoRoute(path: '/home', builder: (context, state) => const HomeDecider()),
    ],
  );
});
