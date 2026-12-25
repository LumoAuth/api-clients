

# AdminAgentStopsReportResponseDataRefusedAfterStopItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**time** | **OffsetDateTime** |  |  [optional] |
|**event** | [**EventEnum**](#EventEnum) |  |  [optional] |
|**mcpServer** | **String** |  |  [optional] |
|**serverName** | **String** |  |  [optional] |
|**reason** | **String** |  |  [optional] |
|**tool** | **String** |  |  [optional] |
|**count** | **Integer** |  |  [optional] |
|**namesAgent** | **Boolean** |  |  [optional] |
|**auditId** | **Integer** |  |  [optional] |



## Enum: EventEnum

| Name | Value |
|---- | -----|
| MCP_TOKEN_REFUSED | &quot;mcp.token.refused&quot; |
| MCP_REQUEST_REFUSED | &quot;mcp.request.refused&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



