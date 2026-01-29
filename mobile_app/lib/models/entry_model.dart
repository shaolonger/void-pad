/// Entry model for display
class EntryModel {
  final String id;
  final String title;
  final String content;
  final DateTime createdAt;
  final DateTime updatedAt;

  EntryModel({
    required this.id,
    required this.title,
    required this.content,
    required this.createdAt,
    required this.updatedAt,
  });

  String get preview {
    final lines = content.split('\n');
    if (lines.isEmpty) return '';
    return lines.first.length > 50
        ? '${lines.first.substring(0, 50)}...'
        : lines.first;
  }
}
