# AdminTetherPolicyUpdateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | **number** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] [default to undefined]
**categories** | **{ [key: string]: string; }** | Category &#x3D;&gt; level. Categories: sessions, prompts, shell, shell_output, file_reads, file_edits, mcp, web, skills, subagents, model, other. | [optional] [default to undefined]
**limits** | [**AdminTetherPolicyUpdateRequestLimits**](AdminTetherPolicyUpdateRequestLimits.md) |  | [optional] [default to undefined]
**redaction** | [**AdminTetherPolicyUpdateRequestRedaction**](AdminTetherPolicyUpdateRequestRedaction.md) |  | [optional] [default to undefined]
**paths** | [**AdminTetherPolicyUpdateRequestPaths**](AdminTetherPolicyUpdateRequestPaths.md) |  | [optional] [default to undefined]
**tools** | **{ [key: string]: boolean; }** | Coding tool &#x3D;&gt; recorded or not. | [optional] [default to undefined]
**notice** | [**AdminTetherPolicyUpdateRequestNotice**](AdminTetherPolicyUpdateRequestNotice.md) |  | [optional] [default to undefined]

## Example

```typescript
import { AdminTetherPolicyUpdateRequest } from '@lumoauth/api-client';

const instance: AdminTetherPolicyUpdateRequest = {
    version,
    categories,
    limits,
    redaction,
    paths,
    tools,
    notice,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
