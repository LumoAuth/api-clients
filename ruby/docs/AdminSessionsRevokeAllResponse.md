# LumoAuthApiClient::AdminSessionsRevokeAllResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **message** | **String** |  | [optional] |
| **revoked_sessions** | **Integer** |  | [optional] |
| **skipped_user_count** | **Integer** | Users who stay signed in, because they hold a permission that the caller does not hold. | [optional] |
| **skipped_user_ids** | **Array&lt;String&gt;** | Ids of these users, at most 100. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminSessionsRevokeAllResponse.new(
  message: 42 session(s) revoked for all users,
  revoked_sessions: 42,
  skipped_user_count: 0,
  skipped_user_ids: null
)
```

