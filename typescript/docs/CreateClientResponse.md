# CreateClientResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**CreateClientResponseData**](CreateClientResponseData.md) |  | [optional] [default to undefined]
**message** | **string** |  | [optional] [default to undefined]
**ignoredFields** | **Array&lt;string&gt;** | Names of the request fields that had no effect: unknown ones, and read-only ones sent with another value (isPublic: send isConfidential). Absent when there are none. | [optional] [default to undefined]

## Example

```typescript
import { CreateClientResponse } from '@lumoauth/api-client';

const instance: CreateClientResponse = {
    data,
    message,
    ignoredFields,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
