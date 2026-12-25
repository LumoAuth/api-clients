# McpServerRuntimeTokenStatusRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Token** | **string** | The access token that the caller presented to the MCP server. | 

## Methods

### NewMcpServerRuntimeTokenStatusRequest

`func NewMcpServerRuntimeTokenStatusRequest(token string, ) *McpServerRuntimeTokenStatusRequest`

NewMcpServerRuntimeTokenStatusRequest instantiates a new McpServerRuntimeTokenStatusRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerRuntimeTokenStatusRequestWithDefaults

`func NewMcpServerRuntimeTokenStatusRequestWithDefaults() *McpServerRuntimeTokenStatusRequest`

NewMcpServerRuntimeTokenStatusRequestWithDefaults instantiates a new McpServerRuntimeTokenStatusRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetToken

`func (o *McpServerRuntimeTokenStatusRequest) GetToken() string`

GetToken returns the Token field if non-nil, zero value otherwise.

### GetTokenOk

`func (o *McpServerRuntimeTokenStatusRequest) GetTokenOk() (*string, bool)`

GetTokenOk returns a tuple with the Token field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetToken

`func (o *McpServerRuntimeTokenStatusRequest) SetToken(v string)`

SetToken sets Token field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


