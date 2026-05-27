import 'package:flutter/material.dart';
import 'package:frontend/screens/web/home/home.dart' as web;
import 'package:frontend/screens/mobile/home/home.dart' as mobile;

class HomeDecider extends StatelessWidget {
  const HomeDecider({super.key});

  @override
  Widget build(BuildContext context) {
    final screenWidth = MediaQuery.of(context).size.width;

    if (screenWidth > 600) {
      return const web.HomePage();
    } else {
      return const mobile.HomePage();
    }
  }
}
