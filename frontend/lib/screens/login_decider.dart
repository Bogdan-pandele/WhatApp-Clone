import 'package:flutter/material.dart';
import 'package:frontend/screens/web/login/login.dart' as web;
import 'package:frontend/screens/mobile/login/login.dart' as mobile;

class LoginDecider extends StatelessWidget {
  const LoginDecider({super.key});

  @override
  Widget build(BuildContext context) {
    final screenWidth = MediaQuery.of(context).size.width;

    if (screenWidth > 600) {
      return const web.LoginPage();
    } else {
      return const mobile.LoginPage();
    }
  }
}
