# # AdminTetherPolicyUpdateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | **int** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional]
**categories** | **array<string,string>** | Category &#x3D;&gt; level. Categories: sessions, prompts, shell, shell_output, file_reads, file_edits, mcp, web, skills, subagents, model, other. | [optional]
**limits** | [**\LumoAuth\ApiClient\Model\AdminTetherPolicyUpdateRequestLimits**](AdminTetherPolicyUpdateRequestLimits.md) |  | [optional]
**redaction** | [**\LumoAuth\ApiClient\Model\AdminTetherPolicyUpdateRequestRedaction**](AdminTetherPolicyUpdateRequestRedaction.md) |  | [optional]
**paths** | [**\LumoAuth\ApiClient\Model\AdminTetherPolicyUpdateRequestPaths**](AdminTetherPolicyUpdateRequestPaths.md) |  | [optional]
**tools** | **array<string,bool>** | Coding tool &#x3D;&gt; recorded or not. | [optional]
**notice** | [**\LumoAuth\ApiClient\Model\AdminTetherPolicyUpdateRequestNotice**](AdminTetherPolicyUpdateRequestNotice.md) |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
