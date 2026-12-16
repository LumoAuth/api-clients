

# AdminTetherPolicyUpdateRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**version** | **Integer** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. |  [optional] |
|**categories** | [**Map&lt;String, InnerEnum&gt;**](#Map&lt;String, InnerEnum&gt;) | Category &#x3D;&gt; level. Categories: sessions, prompts, shell, shell_output, file_reads, file_edits, mcp, web, skills, subagents, model, other. |  [optional] |
|**limits** | [**AdminTetherPolicyUpdateRequestLimits**](AdminTetherPolicyUpdateRequestLimits.md) |  |  [optional] |
|**redaction** | [**AdminTetherPolicyUpdateRequestRedaction**](AdminTetherPolicyUpdateRequestRedaction.md) |  |  [optional] |
|**paths** | [**AdminTetherPolicyUpdateRequestPaths**](AdminTetherPolicyUpdateRequestPaths.md) |  |  [optional] |
|**tools** | **Map&lt;String, Boolean&gt;** | Coding tool &#x3D;&gt; recorded or not. |  [optional] |
|**notice** | [**AdminTetherPolicyUpdateRequestNotice**](AdminTetherPolicyUpdateRequestNotice.md) |  |  [optional] |



## Enum: Map&lt;String, InnerEnum&gt;

| Name | Value |
|---- | -----|
| OFF | &quot;off&quot; |
| METADATA | &quot;metadata&quot; |
| CONTENT | &quot;content&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



