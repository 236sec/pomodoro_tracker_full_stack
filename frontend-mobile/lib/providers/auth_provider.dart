import 'dart:async';
import 'package:app_links/app_links.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:url_launcher/url_launcher.dart';
import '../api_client.dart';

const _storage = FlutterSecureStorage();
final _appLinks = AppLinks();
StreamSubscription<Uri>? _linkSubscription;

/// Auth state
class AuthState {
  final bool isAuthenticated;
  final bool isLoading;
  final String? token;
  final Map<String, dynamic>? user;

  const AuthState({
    this.isAuthenticated = false,
    this.isLoading = true,
    this.token,
    this.user,
  });

  AuthState copyWith({
    bool? isAuthenticated,
    bool? isLoading,
    String? token,
    Map<String, dynamic>? user,
  }) {
    return AuthState(
      isAuthenticated: isAuthenticated ?? this.isAuthenticated,
      isLoading: isLoading ?? this.isLoading,
      token: token ?? this.token,
      user: user ?? this.user,
    );
  }
}

class AuthNotifier extends StateNotifier<AuthState> {
  AuthNotifier() : super(const AuthState()) {
    _init();
  }

  Future<void> _init() async {
    final token = await _storage.read(key: 'jwt');
    if (token != null) {
      state = state.copyWith(token: token);
      await _fetchMe();
    } else {
      state = state.copyWith(isLoading: false);
    }
  }

  Future<void> _fetchMe() async {
    try {
      final data = await apiGet('/auth/me');
      state = state.copyWith(
        user: data,
        isAuthenticated: true,
        isLoading: false,
      );
    } catch (_) {
      await _storage.delete(key: 'jwt');
      state = const AuthState(isLoading: false);
    }
  }

  Future<void> loginWithGoogle(BuildContext context) async {
    await _launchOAuth('google');
  }

  Future<void> loginWithGithub(BuildContext context) async {
    await _launchOAuth('github');
  }

  Future<void> _launchOAuth(String provider) async {
    // Cancel any existing link subscription
    await _linkSubscription?.cancel();

    // Listen for the redirect back from OAuth
    final completer = Completer<String?>();
    _linkSubscription = _appLinks.uriLinkStream.listen((Uri uri) {
      if (uri.scheme == 'pomodoro' && uri.host == 'callback') {
        final token = uri.queryParameters['token'];
        completer.complete(token);
      }
    });

    // Build the OAuth URL with format=json so backend redirects to pomodoro://
    final oauthUrl = Uri.parse('$baseUrl/auth/$provider?format=json');

    try {
      await launchUrl(oauthUrl, mode: LaunchMode.externalApplication);
    } catch (e) {
      completer.complete(null);
      return;
    }

    final token = await completer.future.timeout(
      const Duration(seconds: 120),
      onTimeout: () => null,
    );

    await _linkSubscription?.cancel();

    if (token != null && token.isNotEmpty) {
      await _storage.write(key: 'jwt', value: token);
      state = state.copyWith(token: token);
      await _fetchMe();
    }
  }

  Future<void> logout() async {
    await _storage.delete(key: 'jwt');
    state = const AuthState(isLoading: false);
  }
}

final authProvider = StateNotifierProvider<AuthNotifier, AuthState>((ref) {
  return AuthNotifier();
});
