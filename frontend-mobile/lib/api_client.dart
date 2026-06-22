import 'dart:convert';
import 'dart:io' show Platform;
import 'package:http/http.dart' as http;
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

const _storage = FlutterSecureStorage();

String get baseUrl {
  if (Platform.isAndroid) {
    return 'http://10.0.2.2:3001';
  }
  return 'http://localhost:3001';
}

Future<Map<String, String>> _authHeaders() async {
  final token = await _storage.read(key: 'jwt');
  if (token == null) return {'Content-Type': 'application/json'};
  return {
    'Content-Type': 'application/json',
    'Authorization': 'Bearer $token',
  };
}

Future<dynamic> apiGet(String path) async {
  final headers = await _authHeaders();
  final response = await http.get(
    Uri.parse('$baseUrl$path'),
    headers: headers,
  );
  if (response.statusCode >= 400) {
    final body = jsonDecode(response.body);
    throw ApiException(response.statusCode, body['error'] ?? 'Request failed');
  }
  return jsonDecode(response.body);
}

Future<dynamic> apiPost(String path, Map<String, dynamic> body) async {
  final headers = await _authHeaders();
  final response = await http.post(
    Uri.parse('$baseUrl$path'),
    headers: headers,
    body: jsonEncode(body),
  );
  if (response.statusCode >= 400) {
    final err = jsonDecode(response.body);
    throw ApiException(response.statusCode, err['error'] ?? 'Request failed');
  }
  return jsonDecode(response.body);
}

Future<dynamic> apiPatch(String path, Map<String, dynamic> body) async {
  final headers = await _authHeaders();
  final response = await http.patch(
    Uri.parse('$baseUrl$path'),
    headers: headers,
    body: jsonEncode(body),
  );
  if (response.statusCode >= 400) {
    final err = jsonDecode(response.body);
    throw ApiException(response.statusCode, err['error'] ?? 'Request failed');
  }
  return jsonDecode(response.body);
}

class ApiException implements Exception {
  final int statusCode;
  final String message;
  ApiException(this.statusCode, this.message);

  @override
  String toString() => message;
}
