# McpServerRuntimeToolsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Tools** | [**[]McpServerRuntimeToolsRequestToolsItem**](McpServerRuntimeToolsRequestToolsItem.md) |  | 
**Complete** | Pointer to **bool** | Whether the list is every tool that the server serves. Default true. | [optional] 
**Client** | Pointer to [**McpServerRuntimeToolsRequestClient**](McpServerRuntimeToolsRequestClient.md) |  | [optional] 

## Methods

### NewMcpServerRuntimeToolsRequest

`func NewMcpServerRuntimeToolsRequest(tools []McpServerRuntimeToolsRequestToolsItem, ) *McpServerRuntimeToolsRequest`

NewMcpServerRuntimeToolsRequest instantiates a new McpServerRuntimeToolsRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerRuntimeToolsRequestWithDefaults

`func NewMcpServerRuntimeToolsRequestWithDefaults() *McpServerRuntimeToolsRequest`

NewMcpServerRuntimeToolsRequestWithDefaults instantiates a new McpServerRuntimeToolsRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetTools

`func (o *McpServerRuntimeToolsRequest) GetTools() []McpServerRuntimeToolsRequestToolsItem`

GetTools returns the Tools field if non-nil, zero value otherwise.

### GetToolsOk

`func (o *McpServerRuntimeToolsRequest) GetToolsOk() (*[]McpServerRuntimeToolsRequestToolsItem, bool)`

GetToolsOk returns a tuple with the Tools field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTools

`func (o *McpServerRuntimeToolsRequest) SetTools(v []McpServerRuntimeToolsRequestToolsItem)`

SetTools sets Tools field to given value.


### GetComplete

`func (o *McpServerRuntimeToolsRequest) GetComplete() bool`

GetComplete returns the Complete field if non-nil, zero value otherwise.

### GetCompleteOk

`func (o *McpServerRuntimeToolsRequest) GetCompleteOk() (*bool, bool)`

GetCompleteOk returns a tuple with the Complete field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetComplete

`func (o *McpServerRuntimeToolsRequest) SetComplete(v bool)`

SetComplete sets Complete field to given value.

### HasComplete

`func (o *McpServerRuntimeToolsRequest) HasComplete() bool`

HasComplete returns a boolean if a field has been set.

### GetClient

`func (o *McpServerRuntimeToolsRequest) GetClient() McpServerRuntimeToolsRequestClient`

GetClient returns the Client field if non-nil, zero value otherwise.

### GetClientOk

`func (o *McpServerRuntimeToolsRequest) GetClientOk() (*McpServerRuntimeToolsRequestClient, bool)`

GetClientOk returns a tuple with the Client field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetClient

`func (o *McpServerRuntimeToolsRequest) SetClient(v McpServerRuntimeToolsRequestClient)`

SetClient sets Client field to given value.

### HasClient

`func (o *McpServerRuntimeToolsRequest) HasClient() bool`

HasClient returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


