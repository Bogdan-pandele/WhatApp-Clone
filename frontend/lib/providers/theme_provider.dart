import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_riverpod/legacy.dart';

final themeProvider = StateProvider<ThemeMode>((ref) => ThemeMode.system);

final lightThemeProvider = Provider(
  (lightTheme) => ThemeData(
    brightness: Brightness.light,
    colorScheme: ColorScheme.light(
      surfaceContainerHigh: const Color.fromARGB(255, 161, 160, 160),
    ),
    scaffoldBackgroundColor: Colors.white,
    appBarTheme: AppBarTheme(
      backgroundColor: Colors.green,
      titleTextStyle: TextStyle(color: Colors.black, fontSize: 18),
    ),
    textTheme: TextTheme(bodySmall: TextStyle(color: Colors.black)),
    inputDecorationTheme: InputDecorationTheme(
      enabledBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(16),
        borderSide: BorderSide(color: Colors.grey),
      ),
    ),
  ),
);

final darkThemeProvider = Provider(
  (darkTheme) => ThemeData(
    brightness: Brightness.dark,
    colorScheme: ColorScheme.dark(
      surfaceContainerHigh: const Color.fromARGB(255, 14, 25, 36),
    ),
    scaffoldBackgroundColor: const Color.fromARGB(255, 23, 31, 35),
    appBarTheme: AppBarTheme(
      backgroundColor: Colors.green,
      titleTextStyle: TextStyle(color: Colors.white, fontSize: 18),
    ),
    textTheme: TextTheme(bodySmall: TextStyle(color: Colors.white)),
    inputDecorationTheme: InputDecorationTheme(
      enabledBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(16),
        borderSide: BorderSide(color: Colors.grey),
      ),
    ),
  ),
);
