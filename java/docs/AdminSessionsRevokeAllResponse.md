

# AdminSessionsRevokeAllResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**message** | **String** |  |  [optional] |
|**revokedSessions** | **Integer** |  |  [optional] |
|**skippedUserCount** | **Integer** | Users who stay signed in, because they hold a permission that the caller does not hold. |  [optional] |
|**skippedUserIds** | **List&lt;UUID&gt;** | Ids of these users, at most 100. |  [optional] |



