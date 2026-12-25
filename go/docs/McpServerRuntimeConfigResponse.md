# McpServerRuntimeConfigResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ServerId** | Pointer to **string** |  | [optional] 
**Status** | Pointer to **string** |  | [optional] 
**Resource** | Pointer to **string** |  | [optional] 
**RequireDpop** | Pointer to **bool** |  | [optional] 
**ScopesSupported** | Pointer to **[]string** |  | [optional] 
**TokenLifetime** | Pointer to **int32** |  | [optional] 
**Checks** | Pointer to [**McpServerRuntimeConfigResponseChecks**](McpServerRuntimeConfigResponseChecks.md) |  | [optional] 
**ToolPolicy** | Pointer to [**McpServerRuntimeConfigResponseToolPolicy**](McpServerRuntimeConfigResponseToolPolicy.md) |  | [optional] 
**ToolPinning** | Pointer to [**McpServerRuntimeConfigResponseToolPinning**](McpServerRuntimeConfigResponseToolPinning.md) |  | [optional] 
**Tools** | Pointer to **[]map[string]interface{}** |  | [optional] 
**ReviewUrl** | Pointer to **string** |  | [optional] 

## Methods

### NewMcpServerRuntimeConfigResponse

`func NewMcpServerRuntimeConfigResponse() *McpServerRuntimeConfigResponse`

NewMcpServerRuntimeConfigResponse instantiates a new McpServerRuntimeConfigResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerRuntimeConfigResponseWithDefaults

`func NewMcpServerRuntimeConfigResponseWithDefaults() *McpServerRuntimeConfigResponse`

NewMcpServerRuntimeConfigResponseWithDefaults instantiates a new McpServerRuntimeConfigResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetServerId

`func (o *McpServerRuntimeConfigResponse) GetServerId() string`

GetServerId returns the ServerId field if non-nil, zero value otherwise.

### GetServerIdOk

`func (o *McpServerRuntimeConfigResponse) GetServerIdOk() (*string, bool)`

GetServerIdOk returns a tuple with the ServerId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetServerId

`func (o *McpServerRuntimeConfigResponse) SetServerId(v string)`

SetServerId sets ServerId field to given value.

### HasServerId

`func (o *McpServerRuntimeConfigResponse) HasServerId() bool`

HasServerId returns a boolean if a field has been set.

### GetStatus

`func (o *McpServerRuntimeConfigResponse) GetStatus() string`

GetStatus returns the Status field if non-nil, zero value otherwise.

### GetStatusOk

`func (o *McpServerRuntimeConfigResponse) GetStatusOk() (*string, bool)`

GetStatusOk returns a tuple with the Status field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStatus

`func (o *McpServerRuntimeConfigResponse) SetStatus(v string)`

SetStatus sets Status field to given value.

### HasStatus

`func (o *McpServerRuntimeConfigResponse) HasStatus() bool`

HasStatus returns a boolean if a field has been set.

### GetResource

`func (o *McpServerRuntimeConfigResponse) GetResource() string`

GetResource returns the Resource field if non-nil, zero value otherwise.

### GetResourceOk

`func (o *McpServerRuntimeConfigResponse) GetResourceOk() (*string, bool)`

GetResourceOk returns a tuple with the Resource field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResource

`func (o *McpServerRuntimeConfigResponse) SetResource(v string)`

SetResource sets Resource field to given value.

### HasResource

`func (o *McpServerRuntimeConfigResponse) HasResource() bool`

HasResource returns a boolean if a field has been set.

### GetRequireDpop

`func (o *McpServerRuntimeConfigResponse) GetRequireDpop() bool`

GetRequireDpop returns the RequireDpop field if non-nil, zero value otherwise.

### GetRequireDpopOk

`func (o *McpServerRuntimeConfigResponse) GetRequireDpopOk() (*bool, bool)`

GetRequireDpopOk returns a tuple with the RequireDpop field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRequireDpop

`func (o *McpServerRuntimeConfigResponse) SetRequireDpop(v bool)`

SetRequireDpop sets RequireDpop field to given value.

### HasRequireDpop

`func (o *McpServerRuntimeConfigResponse) HasRequireDpop() bool`

HasRequireDpop returns a boolean if a field has been set.

### GetScopesSupported

`func (o *McpServerRuntimeConfigResponse) GetScopesSupported() []string`

GetScopesSupported returns the ScopesSupported field if non-nil, zero value otherwise.

### GetScopesSupportedOk

`func (o *McpServerRuntimeConfigResponse) GetScopesSupportedOk() (*[]string, bool)`

GetScopesSupportedOk returns a tuple with the ScopesSupported field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetScopesSupported

`func (o *McpServerRuntimeConfigResponse) SetScopesSupported(v []string)`

SetScopesSupported sets ScopesSupported field to given value.

### HasScopesSupported

`func (o *McpServerRuntimeConfigResponse) HasScopesSupported() bool`

HasScopesSupported returns a boolean if a field has been set.

### GetTokenLifetime

`func (o *McpServerRuntimeConfigResponse) GetTokenLifetime() int32`

GetTokenLifetime returns the TokenLifetime field if non-nil, zero value otherwise.

### GetTokenLifetimeOk

`func (o *McpServerRuntimeConfigResponse) GetTokenLifetimeOk() (*int32, bool)`

GetTokenLifetimeOk returns a tuple with the TokenLifetime field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTokenLifetime

`func (o *McpServerRuntimeConfigResponse) SetTokenLifetime(v int32)`

SetTokenLifetime sets TokenLifetime field to given value.

### HasTokenLifetime

`func (o *McpServerRuntimeConfigResponse) HasTokenLifetime() bool`

HasTokenLifetime returns a boolean if a field has been set.

### GetChecks

`func (o *McpServerRuntimeConfigResponse) GetChecks() McpServerRuntimeConfigResponseChecks`

GetChecks returns the Checks field if non-nil, zero value otherwise.

### GetChecksOk

`func (o *McpServerRuntimeConfigResponse) GetChecksOk() (*McpServerRuntimeConfigResponseChecks, bool)`

GetChecksOk returns a tuple with the Checks field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetChecks

`func (o *McpServerRuntimeConfigResponse) SetChecks(v McpServerRuntimeConfigResponseChecks)`

SetChecks sets Checks field to given value.

### HasChecks

`func (o *McpServerRuntimeConfigResponse) HasChecks() bool`

HasChecks returns a boolean if a field has been set.

### GetToolPolicy

`func (o *McpServerRuntimeConfigResponse) GetToolPolicy() McpServerRuntimeConfigResponseToolPolicy`

GetToolPolicy returns the ToolPolicy field if non-nil, zero value otherwise.

### GetToolPolicyOk

`func (o *McpServerRuntimeConfigResponse) GetToolPolicyOk() (*McpServerRuntimeConfigResponseToolPolicy, bool)`

GetToolPolicyOk returns a tuple with the ToolPolicy field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetToolPolicy

`func (o *McpServerRuntimeConfigResponse) SetToolPolicy(v McpServerRuntimeConfigResponseToolPolicy)`

SetToolPolicy sets ToolPolicy field to given value.

### HasToolPolicy

`func (o *McpServerRuntimeConfigResponse) HasToolPolicy() bool`

HasToolPolicy returns a boolean if a field has been set.

### GetToolPinning

`func (o *McpServerRuntimeConfigResponse) GetToolPinning() McpServerRuntimeConfigResponseToolPinning`

GetToolPinning returns the ToolPinning field if non-nil, zero value otherwise.

### GetToolPinningOk

`func (o *McpServerRuntimeConfigResponse) GetToolPinningOk() (*McpServerRuntimeConfigResponseToolPinning, bool)`

GetToolPinningOk returns a tuple with the ToolPinning field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetToolPinning

`func (o *McpServerRuntimeConfigResponse) SetToolPinning(v McpServerRuntimeConfigResponseToolPinning)`

SetToolPinning sets ToolPinning field to given value.

### HasToolPinning

`func (o *McpServerRuntimeConfigResponse) HasToolPinning() bool`

HasToolPinning returns a boolean if a field has been set.

### GetTools

`func (o *McpServerRuntimeConfigResponse) GetTools() []map[string]interface{}`

GetTools returns the Tools field if non-nil, zero value otherwise.

### GetToolsOk

`func (o *McpServerRuntimeConfigResponse) GetToolsOk() (*[]map[string]interface{}, bool)`

GetToolsOk returns a tuple with the Tools field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTools

`func (o *McpServerRuntimeConfigResponse) SetTools(v []map[string]interface{})`

SetTools sets Tools field to given value.

### HasTools

`func (o *McpServerRuntimeConfigResponse) HasTools() bool`

HasTools returns a boolean if a field has been set.

### GetReviewUrl

`func (o *McpServerRuntimeConfigResponse) GetReviewUrl() string`

GetReviewUrl returns the ReviewUrl field if non-nil, zero value otherwise.

### GetReviewUrlOk

`func (o *McpServerRuntimeConfigResponse) GetReviewUrlOk() (*string, bool)`

GetReviewUrlOk returns a tuple with the ReviewUrl field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReviewUrl

`func (o *McpServerRuntimeConfigResponse) SetReviewUrl(v string)`

SetReviewUrl sets ReviewUrl field to given value.

### HasReviewUrl

`func (o *McpServerRuntimeConfigResponse) HasReviewUrl() bool`

HasReviewUrl returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


