

# McpServerToolAuthorizeRequestActor

Single form, user subject: the agent that acts for the user (`act.sub` of the token), when the question is about the user. Limit rules are then counted for this agent, with the subject as the user.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**type** | [**TypeEnum**](#TypeEnum) |  |  [optional] |
|**id** | **String** |  |  [optional] |



## Enum: TypeEnum

| Name | Value |
|---- | -----|
| AGENT | &quot;agent&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



